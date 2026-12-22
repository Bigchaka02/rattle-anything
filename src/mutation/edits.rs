//! Single edits at syntactic expression sites. Leave comments, strings, macros,
//! type syntax and test-only helpers alone.
use std::ops::Range;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

pub(super) struct Edit {
    pub label: String,
    range: Range<usize>,
    replacement: String,
}

impl Edit {
    pub fn apply(&self, source: &str) -> String {
        let mut trial = source.to_owned();
        trial.replace_range(self.range.clone(), &self.replacement);
        trial
    }
}

pub(super) fn plan(source: &str, limit: usize, variants: &[PathBuf]) -> Result<Vec<Edit>> {
    ensure!(
        (1..=64).contains(&limit),
        "mutation limit must be between 1 and 64"
    );
    ensure!(
        variants.len() <= limit,
        "more --variant files than the mutation limit"
    );
    if !variants.is_empty() {
        let mut edits = Vec::new();
        let mut bytes = 0u64;
        for (index, path) in variants.iter().enumerate() {
            let label = format!("variant {}", index + 1);
            ensure!(path.is_file(), "{label} must be a complete port.rs file");
            bytes = bytes.saturating_add(path.metadata()?.len());
            ensure!(
                bytes <= 64 * 1024 * 1024,
                "variant source files exceed 64 MiB in total"
            );
            let replacement = std::fs::read_to_string(path)
                .with_context(|| format!("reading {label} as a complete UTF-8 port.rs"))?;
            ensure!(
                replacement != source,
                "{label} is identical to the original port"
            );
            ensure!(
                !edits.iter().any(|e: &Edit| e.replacement == replacement),
                "{label} duplicates another variant"
            );
            edits.push(Edit {
                label,
                range: 0..source.len(),
                replacement,
            });
        }
        return Ok(edits);
    }

    // Match byte offsets to the original even if the file has a UTF-8 BOM.
    ensure!(
        !source.starts_with('\u{feff}'),
        "remove the UTF-8 BOM from src/port.rs before generating mutations"
    );
    let file = syn::parse_file(source).context("parsing src/port.rs to find mutation sites")?;
    let mut sites = Sites {
        source,
        edits: Vec::new(),
        limit,
    };
    sites.visit_file(&file);
    sites.edits.sort_by_key(|e| e.range.start);
    ensure!(
        !sites.edits.is_empty(),
        "no supported expressions to mutate in src/port.rs. Supply a reviewed --variant file"
    );
    Ok(sites.edits)
}

struct Sites<'a> {
    source: &'a str,
    edits: Vec<Edit>,
    limit: usize,
}

impl Sites<'_> {
    fn add(&mut self, span: Span, replacement: &str, description: &str) {
        let range = span.byte_range();
        if self.edits.len() >= self.limit
            || self
                .source
                .get(range.clone())
                .is_none_or(|s| s.is_empty() || s == replacement)
        {
            return;
        }
        let pos = span.start();
        self.edits.push(Edit {
            label: format!(
                "line {}, column {} — {description}",
                pos.line,
                pos.column + 1
            ),
            range,
            replacement: replacement.into(),
        });
    }
}

// Could this predicate have the requested truth value with `test` disabled?
// Other flags are unknown, so e.g. any(test, unix) stays eligible.
fn possible_in_release(meta: &syn::Meta, wanted: bool) -> bool {
    if let syn::Meta::Path(path) = meta {
        return !wanted || !path.is_ident("test");
    }
    let syn::Meta::List(list) = meta else {
        return true;
    };
    let Ok(args) = list.parse_args_with(
        syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
    ) else {
        return true;
    };
    let all = list.path.is_ident("all");
    if list.path.is_ident("not") && args.len() == 1 {
        possible_in_release(&args[0], !wanted)
    } else if !all && !list.path.is_ident("any") {
        true
    } else if all == wanted {
        args.iter().all(|arg| possible_in_release(arg, wanted))
    } else {
        args.iter().any(|arg| possible_in_release(arg, wanted))
    }
}

fn tests(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "test")
            || (a.path().is_ident("cfg")
                && a.parse_args::<syn::Meta>()
                    .is_ok_and(|cfg| !possible_in_release(&cfg, true)))
    })
}

fn literal_pattern(expr: &syn::ExprMethodCall) -> bool {
    expr.args.len() == 1
        && matches!(expr.args.first(), Some(syn::Expr::Lit(arg))
            if matches!(arg.lit, syn::Lit::Char(_) | syn::Lit::Str(_)))
}

// Check the owner before visiting any initializer, body or nested item.
macro_rules! skip_test_only {
    ($($method:ident: $kind:ident),* $(,)?) => {
        $(
            fn $method(&mut self, node: &'ast syn::$kind) {
                if !tests(&node.attrs) {
                    visit::$method(self, node);
                }
            }
        )*
    };
}

impl<'ast> Visit<'ast> for Sites<'_> {
    fn visit_attribute(&mut self, _attr: &'ast syn::Attribute) {}

    fn visit_type(&mut self, _ty: &'ast syn::Type) {}

    fn visit_generic_argument(&mut self, _arg: &'ast syn::GenericArgument) {}

    fn visit_generics(&mut self, _generics: &'ast syn::Generics) {}

    fn visit_signature(&mut self, _sig: &'ast syn::Signature) {}

    skip_test_only! {
        visit_file: File,
        visit_item_mod: ItemMod,
        visit_item_fn: ItemFn,
        visit_item_const: ItemConst,
        visit_item_static: ItemStatic,
        visit_item_trait: ItemTrait,
        visit_trait_item_const: TraitItemConst,
        visit_trait_item_fn: TraitItemFn,
        visit_item_impl: ItemImpl,
        visit_impl_item_const: ImplItemConst,
        visit_impl_item_fn: ImplItemFn,
        visit_item_enum: ItemEnum,
        visit_variant: Variant,
        visit_local: Local,
        visit_arm: Arm,
        visit_field_value: FieldValue,
        visit_field_pat: FieldPat,
    }

    fn visit_expr(&mut self, expr: &'ast syn::Expr) {
        // A cfg can also guard an expression statement, block or argument.
        // syn exposes these attributes on each concrete expression kind.
        macro_rules! test_expr {
            ($($kind:ident),* $(,)?) => {
                match expr {
                    $(syn::Expr::$kind(node) => tests(&node.attrs),)*
                    _ => false,
                }
            };
        }
        if !test_expr!(
            Array, Assign, Async, Await, Binary, Block, Break, Call, Cast, Closure, Const,
            Continue, Field, ForLoop, Group, If, Index, Infer, Let, Lit, Loop, Macro, Match,
            MethodCall, Paren, Path, Range, RawAddr, Reference, Repeat, Return, Struct, Try,
            TryBlock, Tuple, Unary, Unsafe, While, Yield,
        ) {
            visit::visit_expr(self, expr);
        }
    }

    fn visit_expr_binary(&mut self, expr: &'ast syn::ExprBinary) {
        use syn::BinOp::*;
        self.visit_expr(&expr.left);
        let op = match expr.op {
            Add(_) => "-",
            Sub(_) => "+",
            Mul(_) => "/",
            Div(_) => "*",
            Lt(_) => "<=",
            Le(_) => "<",
            Gt(_) => ">=",
            Ge(_) => ">",
            Eq(_) => "!=",
            Ne(_) => "==",
            And(_) => "||",
            Or(_) => "&&",
            _ => "",
        };
        if !op.is_empty() {
            let span = expr.op.span();
            if let Some(old) = self.source.get(span.byte_range()) {
                self.add(span, op, &format!("change {old} to {op}"));
            }
        }
        self.visit_expr(&expr.right);
    }

    fn visit_expr_lit(&mut self, expr: &'ast syn::ExprLit) {
        if let syn::Lit::Bool(b) = &expr.lit {
            self.add(
                b.span(),
                if b.value { "false" } else { "true" },
                "invert boolean",
            );
        }
    }

    fn visit_expr_unary(&mut self, expr: &'ast syn::ExprUnary) {
        match expr.op {
            syn::UnOp::Neg(_) => self.add(expr.op.span(), "", "remove negation"),
            syn::UnOp::Not(_) => self.add(expr.op.span(), "", "remove inversion"),
            _ => {}
        }
        visit::visit_expr_unary(self, expr);
    }

    fn visit_expr_method_call(&mut self, expr: &'ast syn::ExprMethodCall) {
        self.visit_expr(&expr.receiver);
        let method = expr.method.to_string();
        let replacement = match method.as_str() {
            "min" => "max",
            "max" => "min",
            "floor" => "ceil",
            "ceil" => "floor",
            "is_some" => "is_none",
            "is_none" => "is_some",
            // Both string predicates accept a character or string pattern.
            // Leave membership checks such as `contains(&item)` alone.
            "contains" if literal_pattern(expr) => "starts_with",
            _ => "",
        };
        if !replacement.is_empty() {
            self.add(
                expr.method.span(),
                replacement,
                &format!("change {method} to {replacement}"),
            );
        }
        for arg in &expr.args {
            self.visit_expr(arg);
        }
    }

    fn visit_expr_call(&mut self, expr: &'ast syn::ExprCall) {
        self.visit_expr(&expr.func);
        // Adapters that only call another library can still pass arguments out of order.
        if let (Some(syn::Expr::Path(a)), Some(syn::Expr::Path(b))) =
            (expr.args.first(), expr.args.get(1))
            && !tests(&a.attrs)
            && !tests(&b.attrs)
            && let (Some(a), Some(b)) = (a.path.get_ident(), b.path.get_ident())
            && a != b
            && let Some(both) = a.span().join(b.span())
            && let Some(separator) = self
                .source
                .get(a.span().byte_range().end..b.span().byte_range().start)
        {
            self.add(
                both,
                &format!("{b}{separator}{a}"),
                "swap the first two call arguments",
            );
        }
        // A direct return such as Ok(input) can have no operator to mutate.
        if let syn::Expr::Path(call) = &*expr.func
            && call.path.is_ident("Ok")
            && expr.args.len() == 1
            && let Some(syn::Expr::Path(arg)) = expr.args.first()
            && !tests(&arg.attrs)
            && arg.path.get_ident().is_some()
        {
            self.add(arg.span(), "Default::default()", "return the default value");
        }
        for arg in &expr.args {
            self.visit_expr(arg);
        }
    }
}
