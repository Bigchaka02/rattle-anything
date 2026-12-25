use std::collections::HashSet;

use oxc_ast::ast::{
    BindingPattern, CallExpression, ExportAllDeclaration, ExportFromDeclaration, Expression,
    ImportDeclaration, ImportDeclarationSpecifier, ImportExpression, ModuleExportName, Program,
    TSImportEqualsDeclaration, TSModuleReference, VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};

use super::syntax::{Lines, as_call, as_member, key_name, member_name, text};

pub(super) struct Local {
    pub name: String,
    pub imported: Option<String>,
}

pub(super) struct Import {
    pub package: String,
    pub line: u32,
    pub locals: Vec<Local>,
    type_only: bool,
}

pub(super) struct Specifier {
    pub package: String,
    pub line: u32,
    pub builtin_prefix: bool,
    pub bare: bool,
}

#[derive(Default)]
pub(super) struct Imports {
    list: Vec<Import>,
    values: Vec<Specifier>,
}

impl Imports {
    pub(super) fn read(program: &Program<'_>, lines: &Lines) -> Self {
        let mut reader = Reader {
            lines,
            imports: Self::default(),
            handled: HashSet::new(),
        };
        reader.visit_program(program);
        reader.imports
    }

    pub(super) fn runtime(&self) -> impl Iterator<Item = &Import> {
        self.list.iter().filter(|import| !import.type_only)
    }

    pub(super) fn values(&self) -> &[Specifier] {
        &self.values
    }

    pub(super) fn has(&self, packages: &[&str]) -> bool {
        self.runtime()
            .any(|i| packages.contains(&i.package.as_str()))
    }

    pub(super) fn package_for(&self, name: &str) -> Option<&str> {
        self.list
            .iter()
            .find(|i| i.locals.iter().any(|l| l.name == name))
            .map(|i| i.package.as_str())
    }

    pub(super) fn is_relative(&self, name: &str) -> bool {
        self.package_for(name).is_some_and(is_relative_package)
    }

    pub(super) fn local(&self, name: &str) -> Option<(&str, Option<&str>)> {
        self.list.iter().find_map(|i| {
            i.locals
                .iter()
                .find(|l| l.name == name)
                .map(|l| (i.package.as_str(), l.imported.as_deref()))
        })
    }

    pub(super) fn locals(&self, packages: &[&str]) -> impl Iterator<Item = &Local> {
        self.list
            .iter()
            .filter(move |i| packages.contains(&i.package.as_str()))
            .flat_map(|i| i.locals.iter())
    }
}

pub(super) fn package_of(specifier: &str) -> String {
    let bare = specifier.strip_prefix("node:").unwrap_or(specifier);
    let mut segments = bare.split('/');
    let first = segments.next().unwrap_or_default();
    match (first.starts_with('@'), segments.next()) {
        (true, Some(second)) => format!("{first}/{second}"),
        _ => first.to_string(),
    }
}

pub(super) fn is_relative_package(package: &str) -> bool {
    package.is_empty() || package.starts_with(['.', '/', '#'])
}

struct Reader<'l> {
    lines: &'l Lines,
    imports: Imports,
    handled: HashSet<u32>,
}

impl Reader<'_> {
    fn push(&mut self, specifier: &str, span: oxc_span::Span, locals: Vec<Local>, type_only: bool) {
        self.imports.list.push(Import {
            package: package_of(specifier),
            line: self.lines.of(span),
            locals,
            type_only,
        });
    }

    fn value(&mut self, specifier: &str, span: oxc_span::Span, bare: bool) {
        self.imports.values.push(Specifier {
            package: package_of(specifier),
            line: self.lines.of(span),
            builtin_prefix: specifier.starts_with("node:") || specifier.starts_with("bun:"),
            bare,
        });
    }
}

fn exported_name(name: &ModuleExportName<'_>) -> String {
    match name {
        ModuleExportName::IdentifierName(n) => n.name.as_str().to_string(),
        ModuleExportName::IdentifierReference(n) => n.name.as_str().to_string(),
        ModuleExportName::StringLiteral(s) => s.value.display().to_string(),
    }
}

fn pattern_locals(pattern: &BindingPattern<'_>, whole: Option<&str>) -> Vec<Local> {
    match pattern {
        BindingPattern::BindingIdentifier(id) => vec![Local {
            name: id.name.as_str().to_string(),
            imported: whole.map(str::to_string),
        }],
        BindingPattern::ObjectPattern(object) => object
            .properties
            .iter()
            .filter_map(|p| {
                let local = p.value.get_identifier_name()?;
                Some(Local {
                    name: local.as_str().to_string(),
                    imported: key_name(&p.key),
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn required<'e, 'a>(expr: &'e Expression<'a>) -> Option<(&'e CallExpression<'a>, Option<String>)> {
    if let Some(call) = as_call(expr) {
        return call.common_js_require().map(|_| (call, None));
    }
    let member = as_member(expr)?;
    let call = as_call(member.object())?;
    call.common_js_require()?;
    Some((call, member_name(member)))
}

impl<'a> Visit<'a> for Reader<'_> {
    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        let specifiers = it.specifiers.as_ref();
        let all_types = specifiers.is_some_and(|list| {
            !list.is_empty()
                && list.iter().all(|s| {
                    matches!(s, ImportDeclarationSpecifier::ImportSpecifier(s)
                        if s.import_kind.is_type())
                })
        });
        if !it.import_kind.is_type() && !all_types {
            let bare = specifiers.is_none_or(|list| list.is_empty());
            self.value(&it.source.value.display().to_string(), it.span, bare);
        }
        if !it.import_kind.is_type() {
            let locals = it
                .specifiers
                .iter()
                .flatten()
                .map(|s| match s {
                    ImportDeclarationSpecifier::ImportSpecifier(s) => Local {
                        name: s.local.name.as_str().to_string(),
                        imported: Some(exported_name(&s.imported)),
                    },
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => Local {
                        name: s.local.name.as_str().to_string(),
                        imported: None,
                    },
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => Local {
                        name: s.local.name.as_str().to_string(),
                        imported: None,
                    },
                })
                .collect();
            self.push(
                it.source.value.display().to_string().as_str(),
                it.span,
                locals,
                all_types,
            );
        }
        walk::walk_import_declaration(self, it);
    }

    fn visit_ts_import_equals_declaration(&mut self, it: &TSImportEqualsDeclaration<'a>) {
        if let TSModuleReference::ExternalModuleReference(reference) = &it.module_reference {
            let specifier = reference.expression.value.display().to_string();
            let type_only = it.import_kind.is_type();
            if !type_only {
                self.value(&specifier, it.span, false);
            }
            self.push(
                specifier.as_str(),
                it.span,
                vec![Local {
                    name: it.id.name.as_str().to_string(),
                    imported: None,
                }],
                type_only,
            );
        }
        walk::walk_ts_import_equals_declaration(self, it);
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if let Some((call, member)) = it.init.as_ref().and_then(required)
            && let Some(lit) = call.common_js_require()
        {
            let specifier = lit.value.display().to_string();
            self.handled.insert(call.span.start);
            let locals = pattern_locals(&it.id, member.as_deref());
            self.value(&specifier, call.span, false);
            self.push(&specifier, call.span, locals, false);
        }
        walk::walk_variable_declarator(self, it);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Some(lit) = it.common_js_require()
            && self.handled.insert(it.span.start)
        {
            let specifier = lit.value.display().to_string();
            self.value(&specifier, it.span, true);
            self.push(&specifier, it.span, Vec::new(), false);
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        if let Some(specifier) = text(&it.source) {
            self.value(&specifier, it.span, true);
            self.push(&specifier, it.span, Vec::new(), false);
        }
        walk::walk_import_expression(self, it);
    }

    fn visit_export_from_declaration(&mut self, it: &ExportFromDeclaration<'a>) {
        let all_types =
            !it.specifiers.is_empty() && it.specifiers.iter().all(|s| s.export_kind.is_type());
        if !it.export_kind.is_type() && !all_types {
            self.value(&it.source.value.display().to_string(), it.span, false);
        }
        walk::walk_export_from_declaration(self, it);
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        if !it.export_kind.is_type() {
            self.value(&it.source.value.display().to_string(), it.span, false);
        }
        walk::walk_export_all_declaration(self, it);
    }
}
