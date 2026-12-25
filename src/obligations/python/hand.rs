use std::collections::HashSet;

use tree_sitter::Node;

use super::Ctx;
use super::ast::{literal_string, method_call};
use crate::lang::syntax::{line, named_children, text};
use crate::obligations::Family;

const BY_HAND: &str = "the path is matched by hand";

const PATH_KEYS: &[&str] = &[
    "PATH_INFO",
    "REQUEST_URI",
    "RAW_URI",
    "REQUEST_PATH",
    "path",
    "raw_path",
];

const REQUEST_PARAMS: &[&str] = &["environ", "env", "scope"];

const MATCHERS: &[&str] = &[
    "startswith",
    "endswith",
    "match",
    "fullmatch",
    "search",
    "removeprefix",
];

const LOOK: usize = 400;

#[derive(Default)]
pub(super) struct State {
    paths: HashSet<String>,
}

impl<'t> Ctx<'t> {
    pub(super) fn hand_assign(&mut self, node: Node<'t>) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        if left.kind() == "identifier" && self.carries_path(right) {
            self.hand.paths.insert(self.text(left).to_string());
        }
    }

    pub(super) fn hand_compare(&mut self, node: Node<'t>) {
        let operands = named_children(node);
        let path = operands.iter().any(|n| self.carries_path(*n));
        let literal = operands.iter().any(|n| literal_in(*n, self.source));
        if path && literal {
            self.hand_site(node);
        }
    }

    pub(super) fn hand_call(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let Some(name) = method_name(function, self.source) else {
            return;
        };
        if !MATCHERS.contains(&name) {
            return;
        }
        let receiver = method_call(call, self.source).map(|(r, _)| r);
        let arguments = call.child_by_field_name("arguments");
        let path = receiver.is_some_and(|r| self.carries_path(r))
            || arguments
                .is_some_and(|a| named_children(a).into_iter().any(|n| self.carries_path(n)));
        if path {
            self.hand_site(call);
        }
    }

    pub(super) fn hand_match(&mut self, node: Node<'t>) {
        if node
            .child_by_field_name("subject")
            .is_some_and(|s| self.carries_path(s))
        {
            self.hand_site(node);
        }
    }

    fn hand_site(&mut self, node: Node<'t>) {
        if self.once_per_function(node) {
            self.unresolved(Family::Route, line(node), BY_HAND);
        }
    }

    fn carries_path(&self, node: Node<'t>) -> bool {
        let mut stack = vec![node];
        let mut seen = 0;
        while let Some(current) = stack.pop() {
            seen += 1;
            if seen > LOOK {
                return false;
            }
            if self.is_path_source(current) {
                return true;
            }
            stack.extend(named_children(current));
        }
        false
    }

    fn is_path_source(&self, node: Node<'t>) -> bool {
        match node.kind() {
            "identifier" => self.hand.paths.contains(self.text(node)),
            "attribute" => {
                self.text(node) == "self.path"
                    && super::enclosing_class(node).is_some_and(|class| self.is_raw_handler(class))
            }
            "subscript" => {
                let receiver = node.child_by_field_name("value");
                let index = node.child_by_field_name("subscript");
                receiver.is_some_and(|r| self.is_request_param(r))
                    && index
                        .and_then(|i| literal_string(i, self.source))
                        .is_some_and(|k| PATH_KEYS.contains(&k.as_str()))
            }
            "call" => method_call(node, self.source).is_some_and(|(receiver, method)| {
                method == "get"
                    && self.is_request_param(receiver)
                    && node
                        .child_by_field_name("arguments")
                        .and_then(|a| named_children(a).first().copied())
                        .and_then(|k| literal_string(k, self.source))
                        .is_some_and(|k| PATH_KEYS.contains(&k.as_str()))
            }),
            _ => false,
        }
    }

    fn is_request_param(&self, node: Node<'t>) -> bool {
        node.kind() == "identifier" && REQUEST_PARAMS.contains(&self.text(node))
    }
}

fn literal_in(node: Node, source: &str) -> bool {
    match node.kind() {
        "list" | "tuple" | "set" => named_children(node)
            .into_iter()
            .any(|n| literal_in(n, source)),
        _ => literal_string(node, source).is_some_and(|s| s.starts_with('/')),
    }
}

fn method_name<'a>(function: Node, source: &'a str) -> Option<&'a str> {
    match function.kind() {
        "attribute" => Some(text(function.child_by_field_name("attribute")?, source)),
        _ => None,
    }
}
