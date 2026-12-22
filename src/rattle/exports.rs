//! The glue between the bindings, which rustc compiles, and the port, which Rattle does.
//!
//! Both sides are generated from the signatures in `port.rs`. The bindings call [`Port::calls`],
//! which has the same functions and classes as the port. Each writes its arguments to bytes, calls
//! a C function and reads the reply. [`Port::exports`] is the other end: the root of the Rattle
//! crate. `wire.rs` is the same file on both sides, so the two can't disagree about a type's bytes.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use syn::spanned::Spanned;
use syn::{FnArg, GenericArgument, Item, Pat, PathArguments, ReturnType, Type, Visibility};

/// Types that cross as they are, and ones that cross if their arguments do.
const PLAIN: [&str; 30] = [
    "bool",
    "char",
    "u8",
    "u16",
    "u32",
    "u64",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "isize",
    "f32",
    "f64",
    "String",
    "Value",
    "c_char",
    "c_schar",
    "c_uchar",
    "c_short",
    "c_ushort",
    "c_int",
    "c_uint",
    "c_long",
    "c_ulong",
    "c_longlong",
    "c_ulonglong",
    "c_double",
    "Num",
    "RegExp",
];
const GENERIC: [&str; 8] = [
    "Vec", "Option", "Result", "Box", "HashMap", "BTreeMap", "HashSet", "BTreeSet",
];

/// The generated helpers that a port can import.
pub const HELPERS: [&str; 3] = ["utf16", "js", "pynum"];

/// What a parameter is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
enum By {
    Value(String),
    Text,
    Slice(String),
    Reference(String),
}

/// How a parameter crosses. What the port may change through it comes back in the reply.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pass {
    by: By,
    is_optional: bool,
    is_changed: bool,
}

#[derive(Debug)]
struct Function {
    name: String,
    /// The class that it belongs to.
    class: Option<String>,
    receiver: Option<&'static str>,
    /// The name, the type as written and how it crosses.
    params: Vec<(String, String, Pass)>,
    result: Returned,
}

/// A function that can't cross.
#[derive(Debug)]
struct Refused {
    name: String,
    reason: String,
    /// How `lib.rs` calls it.
    pattern: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Returned {
    Value(String),
    /// `Self`, and the error type of a `Result<Self, E>`.
    Instance(Option<String>),
}

/// The signatures of a port, and the text that the two sides copy from it.
#[derive(Debug)]
pub struct Port {
    text: String,
    /// One path each, such as `std::fmt::Write as _`.
    imports: Vec<String>,
    functions: Vec<Function>,
    refused: Vec<Refused>,
    classes: Vec<String>,
}

impl Port {
    /// Reads the Rust copy and its submodules.
    pub fn read(copy: &Path) -> Result<Self> {
        let source =
            std::fs::read_to_string(copy).with_context(|| format!("reading {}", copy.display()))?;
        let mut port = Self::parse(&source)?;
        let folder = copy.with_extension("");
        if folder.is_dir() {
            for file in super::files_with(&folder, "rs")? {
                port.text.push_str(&std::fs::read_to_string(file)?);
            }
        }
        Ok(port)
    }

    fn parse(source: &str) -> Result<Self> {
        let file = syn::parse_file(source).context("src/port.rt is not in the Rust dialect")?;
        let mut port = Self {
            text: source.to_string(),
            imports: Vec::new(),
            functions: Vec::new(),
            refused: Vec::new(),
            classes: Vec::new(),
        };
        let structs: Vec<String> = file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Struct(it) if is_public(&it.vis) && it.generics.params.is_empty() => {
                    Some(it.ident.to_string())
                }
                _ => None,
            })
            .collect();
        for item in &file.items {
            match item {
                Item::Use(it) if it.attrs.is_empty() => {
                    let mut paths = Vec::new();
                    leaves(&it.tree, "", &mut paths);
                    port.imports.extend(paths.into_iter().filter(|path| {
                        let mut parts = path.split("::");
                        match parts.next() {
                            Some("std" | "core" | "alloc" | "serde_json") => true,
                            Some("crate") => parts.next().is_some_and(|it| {
                                HELPERS.contains(&it.split(' ').next().unwrap_or_default())
                            }),
                            _ => false,
                        }
                    }));
                }
                Item::Fn(it) if is_public(&it.vis) => {
                    port.add(&it.attrs, &it.sig, None);
                }
                Item::Impl(it) if it.trait_.is_none() => {
                    let class = text_of(&*it.self_ty);
                    if !structs.contains(&class) {
                        continue;
                    }
                    for member in &it.items {
                        if let syn::ImplItem::Fn(it) = member
                            && is_public(&it.vis)
                        {
                            port.add(&it.attrs, &it.sig, Some(&class));
                        }
                    }
                }
                _ => {}
            }
        }
        // A struct that nothing outside can make needs no handle.
        port.classes = structs
            .into_iter()
            .filter(|name| {
                port.functions.iter().any(|f| {
                    f.class.as_ref() == Some(name) && matches!(f.result, Returned::Instance(_))
                })
            })
            .collect();
        let classes = port.classes.clone();
        port.functions
            .retain(|f| f.class.as_ref().is_none_or(|it| classes.contains(it)));
        Ok(port)
    }

    fn add(
        &mut self,
        attributes: &[syn::Attribute],
        signature: &syn::Signature,
        class: Option<&str>,
    ) {
        let reason = match function(signature, class) {
            Ok(found) => return self.functions.push(found),
            Err(reason) => reason,
        };
        let name = signature.ident.to_string();
        // `lib.rs` calls a method through a variable. `bridge` marks the ones that it calls.
        let (name, pattern) = match class {
            Some(_) if !attributes.iter().any(|it| text_of(it).contains("Port of")) => return,
            Some(class) => (format!("{class}::{name}"), String::new()),
            None => (
                name.clone(),
                format!(r"\bport\s*::\s*{}\b", regex::escape(&name)),
            ),
        };
        self.refused.push(Refused {
            name,
            reason,
            pattern,
        });
    }

    /// The functions that `lib.rs` calls and that can't cross, each with the reason. A helper of
    /// the port's own doesn't have to.
    pub fn refused(&self, lib_rs: &str) -> Vec<String> {
        self.refused
            .iter()
            .filter(|it| regex::Regex::new(&it.pattern).is_ok_and(|re| re.is_match(lib_rs)))
            .map(|it| format!("`{}`: {}", it.name, it.reason))
            .collect()
    }

    /// Whether the port uses a name, such as that of a helper module. Comments don't count.
    pub fn names(&self, name: &str) -> bool {
        fn within(tokens: proc_macro2::TokenStream, name: &str) -> bool {
            tokens.into_iter().any(|token| match token {
                proc_macro2::TokenTree::Ident(it) => it == name,
                proc_macro2::TokenTree::Group(it) => within(it.stream(), name),
                _ => false,
            })
        }
        // What isn't Rust fails to compile later, with a better message.
        self.text
            .parse()
            .map_or(self.text.contains(name), |it| within(it, name))
    }

    /// The port's functions, as calls to the joined code. `lib.rs` includes this as its `port`.
    pub fn calls(&self, lib: &str, wire: &str) -> String {
        let mut out = format!(
            "// Generated by rattle-anything for a Rattle build: the functions of `port.rt`, as calls\n\
             // to the code that Rattle compiled and `build` joined into this library.\n\n\
             mod wire {{\n{wire}}}\n\n",
        );
        for import in &self.imports {
            let _ = writeln!(out, "#[allow(unused_imports)]\nuse {import};");
        }
        out.push_str("\nunsafe extern \"C\" {\n");
        let _ = writeln!(out, "    fn {lib}_rattle_free(reply: *mut u8);");
        for f in &self.functions {
            let (this, made) = f.pointers();
            let this = if this {
                "this: *mut std::ffi::c_void, "
            } else {
                ""
            };
            let made = if made {
                "made: *mut *mut std::ffi::c_void, "
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "    fn {}({this}{made}args: *const u8, length: usize) -> *mut u8;",
                f.symbol(lib)
            );
        }
        for class in &self.classes {
            let _ = writeln!(
                out,
                "    fn {lib}_rattle_{class}_drop(this: *mut std::ffi::c_void);"
            );
        }
        let _ = write!(
            out,
            "}}\n\n\
             /// Bytes that Rattle allocated, so Rattle frees them: each side has its own heap.\n\
             struct RattleReply(*mut u8);\n\n\
             impl RattleReply {{\n    \
                 fn reader(&self) -> wire::Reader<'_> {{\n        \
                     // SAFETY: `wire::reply` starts each reply with its length, and it lives until the drop.\n        \
                     let bytes = unsafe {{\n            \
                         let length = u64::from_le_bytes(*self.0.cast::<[u8; 8]>());\n            \
                         std::slice::from_raw_parts(self.0, length as usize)\n        \
                     }};\n        \
                     wire::Reader::new(&bytes[wire::REPLY_HEADER..])\n    \
                 }}\n}}\n\n\
             impl Drop for RattleReply {{\n    fn drop(&mut self) {{\n        \
                 // SAFETY: Rattle made this reply, and nothing else frees it.\n        \
                 unsafe {{ {lib}_rattle_free(self.0) }}\n    }}\n}}\n"
        );
        for f in self.functions.iter().filter(|f| f.class.is_none()) {
            let _ = write!(out, "\n{}", f.call(lib, ""));
        }
        for class in &self.classes {
            let _ = write!(
                out,
                "\npub struct {class}(*mut std::ffi::c_void);\n\n\
                 // SAFETY: the port's own `{class}` is behind the pointer, and the Rust copy of the\n\
                 // bindings compiles only if that one is `Send` and `Sync` where they need it.\n\
                 unsafe impl Send for {class} {{}}\nunsafe impl Sync for {class} {{}}\n\n\
                 impl Drop for {class} {{\n    fn drop(&mut self) {{\n        \
                     // SAFETY: a constructor made it, and this is its only owner.\n        \
                     unsafe {{ {lib}_rattle_{class}_drop(self.0) }}\n    }}\n}}\n\n\
                 impl {class} {{\n"
            );
            let own = self
                .functions
                .iter()
                .filter(|f| f.class.as_ref() == Some(class));
            let calls: Vec<String> = own.map(|f| f.call(lib, "    ")).collect();
            let _ = writeln!(out, "{}}}", calls.join("\n"));
        }
        out
    }

    /// The root of the Rattle crate: `port.rt` as a module, and a C function for each call.
    pub fn exports(&self, lib: &str, helpers: &[&str]) -> String {
        let mut out = format!(
            "{}\n\n//! Generated by rattle-anything: C exports of the port, which the bindings call.\n\n\
             pub mod port;\nmod wire;\n",
            super::DIALECT
        );
        for helper in helpers {
            let _ = writeln!(out, "pub mod {helper};");
        }
        out.push('\n');
        for import in &self.imports {
            // The helper modules themselves are declared here already.
            let declared = import
                .strip_prefix("crate::")
                .is_some_and(|it| HELPERS.contains(&it));
            if !declared {
                let _ = writeln!(out, "use {import};");
            }
        }
        let _ = write!(
            out,
            "\n#[global_allocator]\nstatic HEAP: std::alloc::Heap = std::alloc::Heap;\n\n\
             #[unsafe(no_mangle)]\n\
             pub extern \"C\" fn {lib}_rattle_free(reply: *mut u8) {{\n    \
                 wire::free(reply);\n}}\n"
        );
        for f in &self.functions {
            let _ = write!(out, "\n{}", f.export(lib));
        }
        for class in &self.classes {
            let _ = write!(
                out,
                "\n#[unsafe(no_mangle)]\n\
                 pub extern \"C\" fn {lib}_rattle_{class}_drop(this: *mut port::{class}) {{\n    \
                     drop(unsafe {{ Box::from_raw(this) }});\n}}\n"
            );
        }
        out
    }
}

impl Function {
    fn symbol(&self, lib: &str) -> String {
        let name = self.name.trim_start_matches("r#");
        match &self.class {
            Some(class) => format!("{lib}_rattle_{class}_{name}"),
            None => format!("{lib}_rattle_{name}"),
        }
    }

    /// Whether the export takes an instance, and a place for one that it makes.
    fn pointers(&self) -> (bool, bool) {
        (
            self.receiver.is_some(),
            matches!(self.result, Returned::Instance(_)),
        )
    }

    /// The Rust side: the port's signature over a call. Its own names start with `rattle_`, since a
    /// parameter may have any other.
    fn call(&self, lib: &str, indent: &str) -> String {
        let mut params: Vec<String> = Vec::new();
        params.extend(self.receiver.map(ToString::to_string));
        params.extend(
            self.params
                .iter()
                .map(|(name, ty, _)| format!("{name}: {ty}")),
        );
        let result = match &self.result {
            Returned::Value(ty) => ty.clone(),
            Returned::Instance(None) => "Self".into(),
            Returned::Instance(Some(error)) => format!("Result<Self, {error}>"),
        };
        let mutable = if self.params.is_empty() { "" } else { "mut " };
        let mut body = vec![format!("let {mutable}rattle_args: Vec<u8> = Vec::new();")];
        for (name, _, pass) in &self.params {
            let put = |value: &str| match pass.by {
                By::Value(_) | By::Reference(_) => {
                    format!("wire::Wire::put({value}, &mut rattle_args);")
                }
                By::Text => format!("wire::put_text({value}, &mut rattle_args);"),
                By::Slice(_) => format!("wire::put_all({value}, &mut rattle_args);"),
            };
            body.push(if pass.is_optional {
                format!(
                    "wire::Wire::put(&{name}.is_some(), &mut rattle_args);\n\
                     if let Some(it) = &{name} {{\n    {}\n}}",
                    put("&**it")
                )
            } else if matches!(pass.by, By::Value(_)) {
                put(&format!("&{name}"))
            } else {
                put(&format!("&*{name}"))
            });
        }
        let (this, made) = self.pointers();
        if made {
            body.push("let mut rattle_made = std::ptr::null_mut();".into());
        }
        let this = if this { "self.0, " } else { "" };
        let made = if made { "&mut rattle_made, " } else { "" };
        body.push(format!(
            "// SAFETY: the export takes these bytes only for the call, and returns a reply.\n\
             let rattle_reply =\n    \
                 RattleReply(unsafe {{ {}({this}{made}rattle_args.as_ptr(), rattle_args.len()) }});",
            self.symbol(lib)
        ));
        if self.changed().next().is_some() || self.result != Returned::Instance(None) {
            body.push("let mut rattle_reply = rattle_reply.reader();".into());
        }
        for (name, _, pass) in self.changed() {
            let set = |place: &str| match &pass.by {
                By::Slice(item) => format!(
                    "{place}.clone_from_slice(&<Vec<{item}> as wire::Wire>::get(&mut rattle_reply));"
                ),
                _ => format!("*{place} = wire::Wire::get(&mut rattle_reply);"),
            };
            body.push(if pass.is_optional {
                format!("if let Some(it) = {name} {{\n    {}\n}}", set("it"))
            } else {
                set(name)
            });
        }
        body.push(match &self.result {
            Returned::Value(_) => "wire::Wire::get(&mut rattle_reply)".into(),
            Returned::Instance(None) => "Self(rattle_made)".into(),
            Returned::Instance(Some(error)) => format!(
                "<std::result::Result<(), {error}> as wire::Wire>::get(&mut rattle_reply)\n    \
                     .map(|()| Self(rattle_made))"
            ),
        });
        let body: Vec<String> = body
            .iter()
            .flat_map(|it| it.lines())
            .map(|line| format!("{indent}    {line}\n"))
            .collect();
        format!(
            "{indent}pub fn {}({}) -> {result} {{\n{}{indent}}}\n",
            self.name,
            params.join(", "),
            body.concat()
        )
    }

    /// The Rattle side.
    fn export(&self, lib: &str) -> String {
        let class = self.class.as_deref();
        let instance = class.map_or(String::new(), |class| format!("port::{class}"));
        let (this, made) = self.pointers();
        let this = if this {
            format!("rattle_this: *mut {instance}, ")
        } else {
            String::new()
        };
        let made = if made {
            format!("rattle_made: *mut *mut {instance}, ")
        } else {
            String::new()
        };
        let mut body = String::new();
        if !self.params.is_empty() {
            body.push_str("    let mut rattle_args = wire::Reader::new(rattle_args);\n");
        }
        let mut given = Vec::new();
        for (name, _, pass) in &self.params {
            let ty = match &pass.by {
                By::Value(ty) | By::Reference(ty) => ty.clone(),
                By::Text => "String".into(),
                By::Slice(item) => format!("Vec<{item}>"),
            };
            let ty = if pass.is_optional {
                format!("Option<{ty}>")
            } else {
                ty
            };
            let mutable = if pass.is_changed { "mut " } else { "" };
            let _ = writeln!(
                body,
                "    let {mutable}{name}: {ty} = wire::Wire::get(&mut rattle_args);"
            );
            given.push(match (&pass.by, pass.is_optional, pass.is_changed) {
                (By::Value(_), ..) => name.clone(),
                (_, false, _) => format!("&{mutable}{name}"),
                (By::Reference(_), true, false) => format!("{name}.as_ref()"),
                (By::Reference(_), true, true) => format!("{name}.as_mut()"),
                (_, true, false) => format!("{name}.as_deref()"),
                (_, true, true) => format!("{name}.as_deref_mut()"),
            });
        }
        let given = given.join(", ");
        let callee = match self.receiver {
            Some("&mut self") => format!("unsafe {{ &mut *rattle_this }}.{}", self.name),
            Some(_) => format!("unsafe {{ &*rattle_this }}.{}", self.name),
            None if class.is_some() => format!("{instance}::{}", self.name),
            None => format!("port::{}", self.name),
        };
        let _ = writeln!(body, "    let rattle_result = {callee}({given});");
        body.push_str("    let mut rattle_reply = wire::reply();\n");
        for (name, _, pass) in self.changed() {
            let _ = if pass.is_optional {
                writeln!(
                    body,
                    "    if let Some(it) = &{name} {{\n        \
                         wire::Wire::put(it, &mut rattle_reply);\n    }}"
                )
            } else {
                writeln!(body, "    wire::Wire::put(&{name}, &mut rattle_reply);")
            };
        }
        let keep = |it: &str| format!("unsafe {{ *rattle_made = Box::into_raw(Box::new({it})) }}");
        body.push_str(&match &self.result {
            Returned::Value(_) => {
                "    wire::Wire::put(&rattle_result, &mut rattle_reply);\n".to_string()
            }
            Returned::Instance(None) => format!("    {};\n", keep("rattle_result")),
            Returned::Instance(Some(_)) => format!(
                "    let rattle_result = rattle_result.map(|it| {});\n    \
                     wire::Wire::put(&rattle_result, &mut rattle_reply);\n",
                keep("it")
            ),
        });
        format!(
            "#[unsafe(no_mangle)]\npub extern \"C\" fn {}({this}{made}rattle_args: &[u8]) -> *mut u8 {{\n\
             {body}    wire::finish(rattle_reply)\n}}\n",
            self.symbol(lib)
        )
    }

    fn changed(&self) -> impl Iterator<Item = &(String, String, Pass)> {
        self.params.iter().filter(|(_, _, pass)| pass.is_changed)
    }
}

/// The paths that a `use` imports. Those of the port's parent start with `crate`, as the glue is
/// in another module.
fn leaves(tree: &syn::UseTree, before: &str, out: &mut Vec<String>) {
    let module = before.trim_end_matches("::");
    match tree {
        syn::UseTree::Path(it) => {
            let name = it.ident.to_string();
            let name = if before.is_empty() && name == "super" {
                "crate".into()
            } else {
                name
            };
            leaves(&it.tree, &format!("{before}{name}::"), out);
        }
        syn::UseTree::Name(it) if it.ident == "self" => out.push(module.to_string()),
        syn::UseTree::Name(it) => out.push(format!("{before}{}", it.ident)),
        syn::UseTree::Rename(it) if it.ident == "self" => {
            out.push(format!("{module} as {}", it.rename));
        }
        syn::UseTree::Rename(it) => out.push(format!("{before}{} as {}", it.ident, it.rename)),
        syn::UseTree::Glob(_) => out.push(format!("{before}*")),
        syn::UseTree::Group(it) => it.items.iter().for_each(|it| leaves(it, before, out)),
    }
}

fn is_public(it: &Visibility) -> bool {
    matches!(it, Visibility::Public(_))
}

fn text_of(it: &impl Spanned) -> String {
    it.span().source_text().unwrap_or_default()
}

fn function(signature: &syn::Signature, class: Option<&str>) -> Result<Function, String> {
    if signature.asyncness.is_some() {
        return Err("it is async".into());
    }
    let is_generic = signature
        .generics
        .params
        .iter()
        .any(|it| !matches!(it, syn::GenericParam::Lifetime(_)));
    if is_generic {
        return Err("it is generic".into());
    }
    let mut receiver = None;
    let mut params = Vec::new();
    for input in &signature.inputs {
        match input {
            FnArg::Receiver(it) => {
                receiver = match text_of(it).as_str() {
                    "&self" => Some("&self"),
                    "&mut self" => Some("&mut self"),
                    other => return Err(format!("it takes `{other}`")),
                };
            }
            FnArg::Typed(it) => {
                let Pat::Ident(name) = &*it.pat else {
                    return Err(format!("`{}` is a pattern", text_of(&*it.pat)));
                };
                let ty = text_of(&*it.ty);
                let pass = pass(&it.ty).ok_or_else(|| format!("`{}` is a `{ty}`", name.ident))?;
                params.push((name.ident.to_string(), ty, pass));
            }
        }
    }
    let result = match &signature.output {
        ReturnType::Default => Returned::Value("()".into()),
        ReturnType::Type(_, ty) => {
            let text = text_of(&**ty);
            let is_self = |ty: &str| ty == "Self" || Some(ty) == class;
            match arguments(ty).as_slice() {
                _ if is_self(&text) => Returned::Instance(None),
                [ok, error] if named(ty) == "Result" && is_self(&text_of(ok)) && crosses(error) => {
                    Returned::Instance(Some(text_of(error)))
                }
                _ if crosses(ty) => Returned::Value(text),
                _ => return Err(format!("it returns `{text}`")),
            }
        }
    };
    Ok(Function {
        name: signature.ident.to_string(),
        class: class.map(ToString::to_string),
        receiver,
        params,
        result,
    })
}

/// The last segment of a type's path.
fn named(ty: &Type) -> String {
    match ty {
        Type::Path(it) => it
            .path
            .segments
            .last()
            .map(|it| it.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn arguments(ty: &Type) -> Vec<Type> {
    let Type::Path(it) = ty else {
        return Vec::new();
    };
    let Some(PathArguments::AngleBracketed(it)) = it.path.segments.last().map(|it| &it.arguments)
    else {
        return Vec::new();
    };
    it.args
        .iter()
        .filter_map(|it| match it {
            GenericArgument::Type(ty) => Some(ty.clone()),
            _ => None,
        })
        .collect()
}

/// Whether `wire.rs` has this type.
fn crosses(ty: &Type) -> bool {
    match ty {
        Type::Tuple(it) => it.elems.len() <= 6 && it.elems.iter().all(crosses),
        Type::Path(_) => {
            let (name, arguments) = (named(ty), arguments(ty));
            if arguments.is_empty() {
                PLAIN.contains(&name.as_str())
            } else {
                name == "Map" || GENERIC.contains(&name.as_str()) && arguments.iter().all(crosses)
            }
        }
        _ => false,
    }
}

fn pass(ty: &Type) -> Option<Pass> {
    let plain = |by, is_changed| {
        Some(Pass {
            by,
            is_optional: false,
            is_changed,
        })
    };
    match ty {
        Type::Reference(it) => match (&*it.elem, it.mutability.is_some()) {
            (Type::Slice(slice), is_changed) if crosses(&slice.elem) => {
                plain(By::Slice(text_of(&*slice.elem)), is_changed)
            }
            (inner, false) if named(inner) == "str" => plain(By::Text, false),
            (inner, is_changed) if crosses(inner) => {
                plain(By::Reference(text_of(inner)), is_changed)
            }
            _ => None,
        },
        _ if crosses(ty) => plain(By::Value(text_of(ty)), false),
        _ if named(ty) == "Option" => match pass(arguments(ty).first()?)? {
            it if it.is_optional || matches!(it.by, By::Value(_)) => None,
            it => Some(Pass {
                is_optional: true,
                ..it
            }),
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: &str = "\
use crate::{
    js,
    pynum::Num,
};
use {serde_json::Value, std::fmt::Write as _};

/// Port of `slugify` (`a.py:1`).
pub fn slugify(text: String, sep: Option<&str>, out: &mut Vec<u32>) -> Result<Value, String> {
    todo!()
}

pub fn r#move(args: String, result: Option<&mut u32>, r#type: Num) {}

pub fn helper(f: impl Fn()) {}

/// Port of class `Stack` (`a.py:9`): holds the instance state.
pub struct Stack {}

impl Stack {
    pub fn new(capacity: i64) -> Result<Self, String> {
        todo!()
    }
    pub fn push(&mut self, item: &[u8]) -> i64 {
        todo!()
    }
    pub fn doubled(&self) -> Self {
        todo!()
    }
}
";

    #[test]
    fn both_sides_are_valid_and_name_the_same_symbols() {
        let port = Port::parse(PORT).unwrap();
        let (calls, exports) = (port.calls("kit_rs", ""), port.exports("kit_rs", &[]));
        syn::parse_file(&calls).unwrap_or_else(|e| panic!("{e}:\n{calls}"));
        let exports_as_rust = crate::rattle::as_rust(&exports);
        syn::parse_file(&exports_as_rust).unwrap_or_else(|e| panic!("{e}:\n{exports}"));
        for symbol in [
            "free",
            "slugify",
            "move",
            "Stack_new",
            "Stack_push",
            "Stack_doubled",
            "Stack_drop",
        ] {
            let symbol = format!("fn kit_rs_rattle_{symbol}(");
            assert!(
                calls.contains(&symbol) && exports.contains(&symbol),
                "{symbol}"
            );
        }
        assert!(!calls.contains("helper"));
        assert!(
            exports.contains("port::slugify(text, sep.as_deref(), &mut out)"),
            "{exports}"
        );
        assert!(
            calls.contains("*out = wire::Wire::get(&mut rattle_reply);"),
            "{calls}"
        );
        assert!(port.names("js") && port.names("pynum") && !port.names("utf16"));
        assert!(calls.contains("use crate::js;") && !exports.contains("use crate::js;"));
        for import in [
            "use crate::pynum::Num;",
            "use serde_json::Value;",
            "use std::fmt::Write as _;",
        ] {
            assert!(
                calls.contains(import) && exports.contains(import),
                "{import}"
            );
        }
    }

    #[test]
    fn a_function_that_the_bindings_call_and_that_cannot_cross_says_why() {
        let port = Port::parse("pub fn each(f: &dyn Fn()) {}\npub fn own(f: &dyn Fn()) {}\n");
        assert_eq!(
            port.unwrap().refused("let out = port::each(f);"),
            ["`each`: `f` is a `&dyn Fn()`"]
        );
    }
}
