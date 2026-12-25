use std::collections::{HashMap, HashSet};

use oxc_ast::ast::{BindingIdentifier, FormalParameter, FormalParameterRest, Program};
use oxc_ast_visit::{Visit, walk};

#[derive(Default)]
pub(super) struct Bindings {
    counts: HashMap<String, u32>,
    params: HashSet<String>,
    in_param: u32,
}

impl Bindings {
    pub(super) fn read(program: &Program<'_>) -> Self {
        let mut reader = Self::default();
        reader.visit_program(program);
        reader
    }

    pub(super) fn is_ambiguous(&self, name: &str) -> bool {
        self.counts.get(name).is_some_and(|n| *n > 1)
    }

    pub(super) fn count(&self, name: &str) -> u32 {
        self.counts.get(name).copied().unwrap_or(0)
    }

    pub(super) fn is_bound(&self, name: &str) -> bool {
        self.counts.contains_key(name)
    }

    pub(super) fn is_param(&self, name: &str) -> bool {
        self.params.contains(name)
    }
}

impl<'a> Visit<'a> for Bindings {
    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        let name = it.name.as_str().to_string();
        if self.in_param > 0 {
            self.params.insert(name.clone());
        }
        *self.counts.entry(name).or_insert(0) += 1;
        walk::walk_binding_identifier(self, it);
    }

    fn visit_formal_parameter(&mut self, it: &FormalParameter<'a>) {
        self.in_param += 1;
        walk::walk_formal_parameter(self, it);
        self.in_param -= 1;
    }

    fn visit_formal_parameter_rest(&mut self, it: &FormalParameterRest<'a>) {
        self.in_param += 1;
        walk::walk_formal_parameter_rest(self, it);
        self.in_param -= 1;
    }
}
