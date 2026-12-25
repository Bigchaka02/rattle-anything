use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::ast::{Args, is_reference, key, method_call, parameter_names};
use super::{Ctx, Value, Var, clip};
use crate::lang::syntax::{line, named_children, text};
use crate::obligations::Family;

const HARMLESS: &[&str] = &[
    "print",
    "isinstance",
    "issubclass",
    "repr",
    "str",
    "id",
    "type",
    "hasattr",
    "getattr",
    "len",
    "bool",
    "callable",
];

const CLIMB: usize = 8;
const BODY: usize = 5000;
const HOPS: usize = 4;

#[derive(Default)]
pub(super) struct State {
    reported: HashSet<(String, u32)>,
    escapes: RefCell<HashMap<(usize, String), bool>>,
}

enum Use<'t> {
    Consumed,
    Leak(String),
    Local(Node<'t>, String),
}

impl<'t> Ctx<'t> {
    pub(super) fn tracked_reference(&mut self, node: Node<'t>) {
        let var = match node.kind() {
            "identifier" | "attribute" => self.var(node),
            _ => None,
        };
        let Some(var) = var.cloned() else {
            return;
        };
        if matches!(var, Var::Web(_)) {
            return;
        }
        if node.kind() == "identifier" && (!is_reference(node) || self.is_parameter(node)) {
            return;
        }
        let name = key(node, self.source).unwrap_or_default();
        self.leak_check(node, &var, &name);
    }

    pub(super) fn factory_call(&mut self, call: Node<'t>) {
        let Some(function) = call
            .child_by_field_name("function")
            .filter(|f| f.kind() == "identifier")
        else {
            return;
        };
        if !self.returns.contains_key(self.text(function)) {
            return;
        }
        if let Value::Known(var) = self.factory_value(function)
            && !matches!(var, Var::Web(_))
        {
            let name = format!("{}()", self.text(function));
            self.leak_check(call, &var, &name);
        }
    }

    fn leak_check(&mut self, node: Node<'t>, var: &Var, name: &str) {
        let how = match self.use_of(node) {
            Use::Consumed => return,
            Use::Leak(how) => how,
            Use::Local(function, parameter) => {
                if !self.parameter_escapes(function, &parameter, 0) {
                    return;
                }
                let callee = function
                    .child_by_field_name("name")
                    .map_or("", |n| self.text(n));
                format!("passed to {callee}, which hands it on to code outside this file")
            }
        };
        let at = line(node);
        if !self.leaks.reported.insert((name.to_string(), at)) {
            return;
        }
        let (what, families) = match var {
            Var::Parser(..) | Var::Subparsers(_) => (
                format!("argparse parser {name}"),
                [Family::Flag, Family::Command],
            ),
            Var::Click(_) => (
                format!("click command {name}"),
                [Family::Command, Family::Flag],
            ),
            _ => (format!("typer app {name}"), [Family::Command, Family::Flag]),
        };
        let reason = format!("{what} is {how}; what is added to it there is not enumerated");
        for family in families {
            self.unresolved(family, at, reason.clone());
        }
    }

    fn use_of(&self, node: Node<'t>) -> Use<'t> {
        let mut current = node;
        for _ in 0..CLIMB {
            let Some(parent) = current.parent() else {
                return Use::Consumed;
            };
            let is = |field: &str| {
                parent
                    .child_by_field_name(field)
                    .is_some_and(|n| n.id() == current.id())
            };
            match parent.kind() {
                "parenthesized_expression" | "conditional_expression" | "await" => {
                    current = parent;
                }
                "attribute"
                | "call"
                | "expression_statement"
                | "comparison_operator"
                | "not_operator"
                | "boolean_operator"
                | "global_statement"
                | "nonlocal_statement"
                | "delete_statement"
                | "if_statement"
                | "elif_clause"
                | "while_statement"
                | "assert_statement"
                | "return_statement"
                | "yield"
                | "interpolation"
                | "subscript" => return Use::Consumed,
                "assignment" | "augmented_assignment" if !is("right") => return Use::Consumed,
                "assignment" => return self.stored(parent),
                "argument_list" => return self.argument_use(parent, current, None),
                "keyword_argument" if is("value") => {
                    let keyword = parent
                        .child_by_field_name("name")
                        .map(|n| self.text(n).to_string());
                    return match parent.parent() {
                        Some(list) => self.argument_use(list, parent, keyword),
                        None => Use::Consumed,
                    };
                }
                "list" | "tuple" if self.is_parents_list(parent) => return Use::Consumed,
                "list" | "tuple" | "set" | "dictionary" | "pair" | "expression_list" => {
                    return Use::Leak("stored in a collection".to_string());
                }
                kind => {
                    return Use::Leak(format!(
                        "used in an expression of kind {}",
                        kind.replace('_', " ")
                    ));
                }
            }
        }
        Use::Leak("used in an expression that is not followed".to_string())
    }

    fn stored(&self, assignment: Node<'t>) -> Use<'t> {
        let Some(left) = assignment.child_by_field_name("left") else {
            return Use::Consumed;
        };
        let followed = left.kind() == "identifier"
            || (left.kind() == "attribute"
                && key(left, self.source).is_some_and(|k| k.starts_with("self.")));
        if followed {
            Use::Consumed
        } else {
            Use::Leak(format!("stored in {}", clip(self.text(left))))
        }
    }

    fn is_parents_list(&self, list: Node<'t>) -> bool {
        list.parent().is_some_and(|k| {
            k.kind() == "keyword_argument"
                && k.child_by_field_name("name")
                    .is_some_and(|n| self.text(n) == "parents")
        })
    }

    fn argument_use(&self, list: Node<'t>, argument: Node<'t>, keyword: Option<String>) -> Use<'t> {
        let Some(call) = list.parent().filter(|c| c.kind() == "call") else {
            return Use::Leak("used in a class or decorator argument".to_string());
        };
        if let Some((_, method)) = method_call(call, self.source)
            && matches!(method.as_str(), "add_command" | "add_typer")
        {
            return Use::Consumed;
        }
        let Some(function) = call.child_by_field_name("function") else {
            return Use::Consumed;
        };
        let callee = self.text(function);
        if function.kind() == "identifier" && HARMLESS.contains(&callee) {
            return Use::Consumed;
        }
        if function.kind() == "identifier"
            && let Some(definition) = self.functions.get(callee)
        {
            let names = parameter_names(*definition, self.source);
            let parameter = match keyword {
                Some(k) => Some(k),
                None => {
                    let args = Args::read(call, self.source);
                    args.positional
                        .iter()
                        .position(|n| n.id() == argument.id())
                        .and_then(|i| names.get(i).cloned())
                }
            };
            return match parameter {
                Some(p) => Use::Local(*definition, p),
                None => Use::Leak(format!("passed to {}", clip(callee))),
            };
        }
        Use::Leak(format!("passed to {}", clip(callee)))
    }

    fn parameter_escapes(&self, function: Node<'t>, parameter: &str, hops: usize) -> bool {
        let cache_key = (function.id(), parameter.to_string());
        if let Some(known) = self.leaks.escapes.borrow().get(&cache_key) {
            return *known;
        }
        self.leaks
            .escapes
            .borrow_mut()
            .insert(cache_key.clone(), false);
        let escapes = hops >= HOPS || self.body_escapes(function, parameter, hops);
        self.leaks.escapes.borrow_mut().insert(cache_key, escapes);
        escapes
    }

    fn body_escapes(&self, function: Node<'t>, parameter: &str, hops: usize) -> bool {
        let Some(body) = function.child_by_field_name("body") else {
            return false;
        };
        let mut stack = vec![body];
        let mut seen = 0;
        while let Some(node) = stack.pop() {
            seen += 1;
            if seen > BODY {
                return true;
            }
            if node.kind() == "identifier"
                && text(node, self.source) == parameter
                && is_reference(node)
            {
                match self.use_of(node) {
                    Use::Consumed => {}
                    Use::Leak(_) => return true,
                    Use::Local(next, name) => {
                        if self.parameter_escapes(next, &name, hops + 1) {
                            return true;
                        }
                    }
                }
            }
            stack.extend(named_children(node));
        }
        false
    }
}
