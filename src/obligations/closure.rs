use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::facts::normalize;
use super::python_modules;
use super::ts_file;
use crate::lang::Lang;
use crate::ts::tsconfig::PathAliases;

const NEVER: [&str; 2] = [".git", "node_modules"];

const TS_SOURCES: [&str; 6] = ["ts", "mts", "cts", "js", "mjs", "cjs"];

const NATIVE: [&str; 2] = ["node", "wasm"];

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Followed {
    File(String),
    Ignored,
    Unfollowed(String),
}

pub(super) struct Resolver<'a> {
    pub root: &'a Path,
    pub lang: Lang,
    pub bases: &'a [String],
    pub declared: &'a HashSet<String>,
    pub workspace: &'a HashSet<String>,
    pub has_dependencies: bool,
    pub aliases: RefCell<HashMap<String, PathAliases>>,
}

impl Resolver<'_> {
    pub fn follow(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        match self.lang {
            Lang::Ts => self.follow_ts(from, spec, type_only),
            Lang::Python => self.follow_python(from, spec, type_only),
            _ => Followed::Ignored,
        }
    }

    pub fn owns(&self, from: &str, package: &str, specs: &[&str]) -> bool {
        let tried: Vec<&str> = if specs.is_empty() {
            vec![package]
        } else {
            specs.to_vec()
        };
        match self.lang {
            Lang::Ts => {
                self.workspace.contains(package)
                    || tried
                        .iter()
                        .any(|spec| matches!(self.follow(from, spec, false), Followed::File(_)))
            }
            Lang::Python => tried.iter().any(|spec| {
                matches!(self.follow(from, spec, false), Followed::File(_))
                    || self.namespace_package(from, spec)
            }),
            _ => false,
        }
    }

    fn namespace_package(&self, from: &str, spec: &str) -> bool {
        let top = spec.split('.').next().unwrap_or(spec);
        if top.is_empty() {
            return false;
        }
        let beside = from.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        self.bases
            .iter()
            .chain(std::iter::once(&beside))
            .map(|base| {
                if base.is_empty() {
                    top.to_string()
                } else {
                    format!("{base}/{top}")
                }
            })
            .any(|dir| {
                !skipped(self.root, self.lang, &format!("{dir}/x")) && self.root.join(dir).is_dir()
            })
    }

    fn follow_python(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        let candidates = python_modules(from, spec, self.bases);
        if let Some(file) = self.first_readable(candidates.clone()) {
            return Followed::File(file);
        }
        if type_only {
            return Followed::Ignored;
        }
        if let Some(hidden) = self.unread_code(&candidates) {
            return not_read(spec, &hidden);
        }
        if !spec.starts_with('.') {
            return Followed::Ignored;
        }
        let folder = candidates
            .iter()
            .filter_map(|c| c.strip_suffix("__init__.py"))
            .map(|d| d.trim_end_matches('/'))
            .find(|d| self.root.join(d).is_dir());
        match folder {
            Some(dir) if skipped(self.root, self.lang, &format!("{dir}/x")) => not_read(spec, dir),
            Some(_) => Followed::Ignored,
            None => Followed::Unfollowed(format!(
                "import \"{spec}\" is not followed: no file of the repository backs it \
                 (a compiled or generated module?)"
            )),
        }
    }

    fn follow_ts(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        if spec.starts_with("./") || spec.starts_with("../") {
            let candidates = ts_file::candidates(from, spec);
            if let Some(file) = self.first_readable(candidates.clone()) {
                return Followed::File(file);
            }
            if type_only {
                return Followed::Ignored;
            }
            if let Some(hidden) = self.unread_code(&candidates) {
                return not_read(spec, &hidden);
            }
            let declarations = |c: &String| {
                c.strip_suffix(".ts")
                    .filter(|stem| !stem.ends_with(".d"))
                    .is_some_and(|stem| self.root.join(format!("{stem}.d.ts")).is_file())
            };
            if candidates
                .iter()
                .any(|c| self.root.join(c).is_file() || declarations(c))
            {
                return Followed::Ignored;
            }
            return Followed::Unfollowed(format!(
                "import \"{spec}\" is not followed: no file of the repository backs it \
                 (a generated file?)"
            ));
        }
        if crate::ts::scan::platform_of(spec).is_some() {
            return Followed::Ignored;
        }
        if let Some(found) = self.alias(from, spec) {
            return match found {
                Some(file) => Followed::File(file),
                None if type_only => Followed::Ignored,
                None => unfollowed(spec),
            };
        }
        if type_only || self.declared.contains(crate::ts::deps::package_name(spec)) {
            return Followed::Ignored;
        }
        let alias_shaped = spec.starts_with(['#', '~']) || spec.starts_with("@/");
        if alias_shaped || self.has_dependencies {
            return unfollowed(spec);
        }
        Followed::Ignored
    }

    fn alias(&self, from: &str, spec: &str) -> Option<Option<String>> {
        let dir = from.rsplit_once('/').map_or("", |(d, _)| d);
        let bases = self
            .aliases
            .borrow_mut()
            .entry(dir.to_string())
            .or_insert_with(|| PathAliases::nearest(self.root, dir))
            .candidates(spec);
        if bases.is_empty() {
            return None;
        }
        Some(
            bases
                .iter()
                .filter_map(|b| normalize(b))
                .find_map(|b| self.first_readable(ts_file::expand(&b))),
        )
    }

    fn first_readable(&self, candidates: Vec<String>) -> Option<String> {
        candidates
            .into_iter()
            .find(|c| readable(self.root, self.lang, c))
    }

    fn unread_code(&self, candidates: &[String]) -> Option<String> {
        candidates
            .iter()
            .find(|c| {
                let name = c.rsplit('/').next().unwrap_or("");
                let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
                let code = match self.lang {
                    Lang::Ts => {
                        (TS_SOURCES.contains(&ext)
                            || crate::ts::discover::UI_EXTS.contains(&ext)
                            || NATIVE.contains(&ext))
                            && !name.contains(".d.")
                    }
                    Lang::Python => ext == "py",
                    _ => false,
                };
                code && !readable(self.root, self.lang, c) && self.root.join(c.as_str()).is_file()
            })
            .cloned()
    }
}

fn not_read(spec: &str, file: &str) -> Followed {
    Followed::Unfollowed(format!(
        "import \"{spec}\" is not followed: it loads {file}, which the scan does not read"
    ))
}

fn unfollowed(spec: &str) -> Followed {
    Followed::Unfollowed(format!(
        "import \"{spec}\" is not followed: it is neither a relative path, a resolved alias nor \
         a declared package"
    ))
}

pub(super) fn package_roots(root: &Path, lang: Lang, files: &[String]) -> BTreeSet<String> {
    let with_init: HashSet<&str> = files
        .iter()
        .filter_map(|f| f.strip_suffix("/__init__.py"))
        .collect();
    with_init
        .iter()
        .filter(|dir| !skipped(root, lang, &format!("{dir}/__init__.py")))
        .filter_map(|dir| {
            let parent = dir.rsplit_once('/').map_or("", |(p, _)| p);
            (!with_init.contains(parent)).then(|| parent.to_string())
        })
        .collect()
}

fn skipped(root: &Path, lang: Lang, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let dirs = parts.len().saturating_sub(1);
    (1..=dirs).any(|n| {
        NEVER.contains(&parts[n - 1]) || crate::lang::skips_dir(lang, root, &parts[..n].join("/"))
    })
}

fn readable(root: &Path, lang: Lang, path: &str) -> bool {
    if skipped(root, lang, path) {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or("");
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let right_kind = match lang {
        Lang::Ts => TS_SOURCES.contains(&ext) && !name.contains(".d."),
        Lang::Python => ext == "py",
        _ => false,
    };
    right_kind && root.join(path).is_file()
}
