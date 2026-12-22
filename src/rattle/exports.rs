//! The glue between the bindings, which rustc compiles, and the port, which Rattle does.
//!
//! Both sides are generated from the signatures in `port.rs`. The bindings call [`Port::calls`],
//! which has the same functions and classes as the port. Each writes its arguments to bytes, calls
//! a C function and reads the reply. [`Port::exports`] is the other end: the root of the Rattle
//! crate. `wire.rs` is the same file on both sides, so the two can't disagree about a type's bytes.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use syn::spanned::Spanned;
use syn::{FnArg, GenericArgument, Item, Pat, PathArguments, ReturnType, Type, Visibility};

/// Types that cross as they are, and ones that cross if their arguments do.
const PLAIN: [&str; 29] = [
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
];
const GENERIC: [&str; 8] = [
    "Vec", "Option", "Result", "Box", "HashMap", "BTreeMap", "HashSet", "BTreeSet",
];

/// How a parameter crosses.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pass {
    Value(String),
    Text,
    Slice(String),
    OptionalText,
    OptionalSlice(String),
    Shared(String),
    Changed(String),
    ChangedSlice(String),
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
    imports: Vec<String>,
    functions: Vec<Function>,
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
                Item::Use(it) => {
                    let text = text_of(it);
                    if ["use std::", "use serde_json::", "use crate::pynum::"]
                        .iter()
                        .any(|start| text.trim_start_matches("pub ").starts_with(start))
                    {
                        port.imports.push(text);
                    }
                }
                Item::Fn(it) if is_public(&it.vis) => {
                    port.add(&it.attrs, &it.sig, None)?;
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
                            port.add(&it.attrs, &it.sig, Some(&class))?;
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

    /// Adds a function that can cross. A helper that can't is left out, but one that the bindings
    /// call, which says `Port of`, is an error.
    fn add(
        &mut self,
        attributes: &[syn::Attribute],
        signature: &syn::Signature,
        class: Option<&str>,
    ) -> Result<()> {
        match function(signature, class) {
            Ok(found) => self.functions.push(found),
            Err(reason) => {
                let is_ported = attributes.iter().any(|it| text_of(it).contains("Port of"));
                if is_ported {
                    bail!(
                        "`{}` in src/port.rt can't be called through Rattle: {reason}. Use owned \
                         numbers, strings, collections or `serde_json::Value`, or keep it in the \
                         original",
                        signature.ident
                    );
                }
            }
        }
        Ok(())
    }

    /// Whether the port uses the crate's helper module `name`.
    pub fn names(&self, name: &str) -> bool {
        ["crate", "super"].iter().any(|it| {
            self.text.contains(&format!("{it}::{name}"))
                || self.text.contains(&format!("{it}::{{{name}"))
        })
    }

    pub fn names_json(&self) -> bool {
        self.text.contains("serde_json")
    }

    /// The port's functions, as calls to the joined code. `lib.rs` includes this as its `port`.
    pub fn calls(&self, lib: &str, wire: &str) -> String {
        let mut out = format!(
            "// Generated by rattle-anything for a Rattle build: the functions of `port.rt`, as calls\n\
             // to the code that Rattle compiled and `build` joined into this library.\n\n\
             mod wire {{\n{wire}}}\n\n\
             #[allow(unused_imports)]\nuse std::ffi::c_void;\n\
             #[allow(unused_imports)]\nuse wire::{{Reader, Wire}};\n",
        );
        for import in &self.imports {
            let _ = writeln!(out, "#[allow(unused_imports)]\n{import}");
        }
        out.push_str("\nunsafe extern \"C\" {\n");
        let _ = writeln!(out, "    fn {lib}_rattle_free(reply: *mut u8);");
        for f in &self.functions {
            let this = match (&f.receiver, &f.result) {
                (Some(_), _) => "this: *mut c_void, ",
                (None, Returned::Instance(_)) => "made: *mut *mut c_void, ",
                _ => "",
            };
            let _ = writeln!(
                out,
                "    fn {}({this}args: *const u8, length: usize) -> *mut u8;",
                f.symbol(lib)
            );
        }
        for class in &self.classes {
            let _ = writeln!(out, "    fn {lib}_rattle_{class}_drop(this: *mut c_void);");
        }
        let _ = write!(
            out,
            "}}\n\n\
             /// Bytes that Rattle allocated, so Rattle frees them: each side has its own heap.\n\
             struct Reply(*mut u8);\n\n\
             impl Reply {{\n    \
                 fn reader(&self) -> Reader<'_> {{\n        \
                     // SAFETY: `wire::reply` starts each reply with its length, and it lives until the drop.\n        \
                     let bytes = unsafe {{\n            \
                         let length = u64::from_le_bytes(*self.0.cast::<[u8; 8]>());\n            \
                         std::slice::from_raw_parts(self.0, length as usize)\n        \
                     }};\n        \
                     Reader::new(&bytes[wire::REPLY_HEADER..])\n    \
                 }}\n}}\n\n\
             impl Drop for Reply {{\n    fn drop(&mut self) {{\n        \
                 // SAFETY: Rattle made this reply, and nothing else frees it.\n        \
                 unsafe {{ {lib}_rattle_free(self.0) }}\n    }}\n}}\n"
        );
        for f in self.functions.iter().filter(|f| f.class.is_none()) {
            let _ = write!(out, "\n{}", f.call(lib, ""));
        }
        for class in &self.classes {
            let _ = write!(
                out,
                "\npub struct {class}(*mut c_void);\n\n\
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
        out.push_str("\nuse std::alloc::Heap;\nuse wire::{Reader, Wire};\n");
        for import in &self.imports {
            let _ = writeln!(out, "{}", import.trim_start_matches("pub "));
        }
        let _ = write!(
            out,
            "\n#[global_allocator]\nstatic HEAP: Heap = Heap;\n\n\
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
        match &self.class {
            Some(class) => format!("{lib}_rattle_{class}_{}", self.name),
            None => format!("{lib}_rattle_{}", self.name),
        }
    }

    /// The Rust side: the port's signature over a call.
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
        let mut body = vec![format!("let {mutable}args: Vec<u8> = Vec::new();")];
        for (name, _, pass) in &self.params {
            body.push(match pass {
                Pass::Value(_) => format!("{name}.put(&mut args);"),
                Pass::Shared(_) | Pass::Changed(_) => format!("(*{name}).put(&mut args);"),
                Pass::Text => format!("wire::put_text({name}, &mut args);"),
                Pass::Slice(_) | Pass::ChangedSlice(_) => {
                    format!("wire::put_all({name}, &mut args);")
                }
                Pass::OptionalText | Pass::OptionalSlice(_) => {
                    let put = if *pass == Pass::OptionalText {
                        "put_text"
                    } else {
                        "put_all"
                    };
                    format!(
                        "{name}.is_some().put(&mut args);\n\
                         if let Some(it) = {name} {{\n    wire::{put}(it, &mut args);\n}}"
                    )
                }
            });
        }
        let this = match (self.receiver, &self.result) {
            (Some(_), _) => "self.0, ",
            (None, Returned::Instance(_)) => {
                body.push("let mut made = std::ptr::null_mut();".into());
                "&mut made, "
            }
            _ => "",
        };
        body.push(format!(
            "// SAFETY: the export takes these bytes only for the call, and returns a reply.\n\
             let reply = Reply(unsafe {{ {}({this}args.as_ptr(), args.len()) }});",
            self.symbol(lib)
        ));
        let changed: Vec<&(String, String, Pass)> = self.changed().collect();
        let reads_reply = !changed.is_empty() || self.result != Returned::Instance(None);
        if reads_reply {
            body.push("let mut reply = reply.reader();".into());
        }
        for (name, _, pass) in changed {
            body.push(match pass {
                Pass::ChangedSlice(item) => {
                    format!("{name}.clone_from_slice(&Vec::<{item}>::get(&mut reply));")
                }
                _ => format!("*{name} = Wire::get(&mut reply);"),
            });
        }
        body.push(match &self.result {
            Returned::Value(_) => "Wire::get(&mut reply)".into(),
            Returned::Instance(None) => "Self(made)".into(),
            Returned::Instance(Some(error)) => {
                format!("Result::<(), {error}>::get(&mut reply).map(|()| Self(made))")
            }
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
        let this = match (self.receiver, &self.result, class) {
            (Some(_), _, Some(class)) => format!("this: *mut port::{class}, "),
            (None, Returned::Instance(_), Some(class)) => {
                format!("made: *mut *mut port::{class}, ")
            }
            _ => String::new(),
        };
        let mut body = String::new();
        if !self.params.is_empty() {
            body.push_str("    let mut args = Reader::new(args);\n");
        }
        let mut given = Vec::new();
        for (name, _, pass) in &self.params {
            let (ty, by) = match pass {
                Pass::Value(ty) => (ty.clone(), name.clone()),
                Pass::Shared(ty) => (ty.clone(), format!("&{name}")),
                Pass::Changed(ty) => (ty.clone(), format!("&mut {name}")),
                Pass::Text => ("String".into(), format!("&{name}")),
                Pass::Slice(item) => (format!("Vec<{item}>"), format!("&{name}")),
                Pass::ChangedSlice(item) => (format!("Vec<{item}>"), format!("&mut {name}")),
                Pass::OptionalText => ("Option<String>".into(), format!("{name}.as_deref()")),
                Pass::OptionalSlice(item) => {
                    (format!("Option<Vec<{item}>>"), format!("{name}.as_deref()"))
                }
            };
            let mutable = if matches!(pass, Pass::Changed(_) | Pass::ChangedSlice(_)) {
                "mut "
            } else {
                ""
            };
            let _ = writeln!(
                body,
                "    let {mutable}{name}: {ty} = Wire::get(&mut args);"
            );
            given.push(by);
        }
        let given = given.join(", ");
        let callee = match (self.receiver, class) {
            (Some("&mut self"), _) => format!("unsafe {{ &mut *this }}.{}", self.name),
            (Some(_), _) => format!("unsafe {{ &*this }}.{}", self.name),
            (None, Some(class)) => format!("port::{class}::{}", self.name),
            (None, None) => format!("port::{}", self.name),
        };
        let _ = writeln!(body, "    let result = {callee}({given});");
        body.push_str("    let mut reply = wire::reply();\n");
        for (name, _, _) in self.changed() {
            let _ = writeln!(body, "    {name}.put(&mut reply);");
        }
        let keep = "unsafe { *made = Box::into_raw(Box::new(it)) }";
        match &self.result {
            Returned::Value(_) => body.push_str("    result.put(&mut reply);\n"),
            Returned::Instance(None) => {
                let _ = writeln!(body, "    {}", keep.replace("(it)", "(result)") + ";");
            }
            Returned::Instance(Some(_)) => {
                let _ = writeln!(body, "    result.map(|it| {keep}).put(&mut reply);");
            }
        }
        format!(
            "#[unsafe(no_mangle)]\npub extern \"C\" fn {}({this}args: &[u8]) -> *mut u8 {{\n\
             {body}    wire::finish(reply)\n}}\n",
            self.symbol(lib)
        )
    }

    fn changed(&self) -> impl Iterator<Item = &(String, String, Pass)> {
        self.params
            .iter()
            .filter(|(_, _, pass)| matches!(pass, Pass::Changed(_) | Pass::ChangedSlice(_)))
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
    match ty {
        Type::Reference(it) => match (&*it.elem, it.mutability.is_some()) {
            (Type::Slice(slice), is_mutable) if crosses(&slice.elem) => {
                let item = text_of(&*slice.elem);
                Some(if is_mutable {
                    Pass::ChangedSlice(item)
                } else {
                    Pass::Slice(item)
                })
            }
            (inner, false) if named(inner) == "str" => Some(Pass::Text),
            (inner, true) if crosses(inner) => Some(Pass::Changed(text_of(inner))),
            (inner, false) if crosses(inner) => Some(Pass::Shared(text_of(inner))),
            _ => None,
        },
        _ if crosses(ty) => Some(Pass::Value(text_of(ty))),
        _ if named(ty) == "Option" => match pass(arguments(ty).first()?)? {
            Pass::Text => Some(Pass::OptionalText),
            Pass::Slice(item) => Some(Pass::OptionalSlice(item)),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: &str = "\
use serde_json::Value;

/// Port of `slugify` (`a.py:1`).
pub fn slugify(text: String, sep: Option<&str>, out: &mut Vec<u32>) -> Result<Value, String> {
    todo!()
}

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
}
";

    #[test]
    fn both_sides_are_valid_and_name_the_same_symbols() {
        let port = Port::parse(PORT).unwrap();
        let (calls, exports) = (port.calls("kit_rs", ""), port.exports("kit_rs", &[]));
        syn::parse_file(&calls).unwrap_or_else(|e| panic!("{e}:\n{calls}"));
        let exports_as_rust = crate::rattle::as_rust(&exports);
        syn::parse_file(&exports_as_rust).unwrap_or_else(|e| panic!("{e}:\n{exports}"));
        for symbol in ["free", "slugify", "Stack_new", "Stack_push", "Stack_drop"] {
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
        assert!(calls.contains("*out = Wire::get(&mut reply);"), "{calls}");
    }

    #[test]
    fn a_ported_function_that_cannot_cross_says_why() {
        let port = "/// Port of `each` (`a.ts:1`).\npub fn each(f: &dyn Fn()) {}\n";
        let err = Port::parse(port).unwrap_err().to_string();
        assert!(err.contains("`f` is a `&dyn Fn()`"), "{err}");
    }
}
