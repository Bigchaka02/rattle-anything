use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::{Component, Path};

use tree_sitter::Node;

use super::ast::{Args, literal_string, literal_strings};
use crate::lang::syntax::{self, line, named_children, text};
use crate::obligations::Family;
use crate::obligations::gaps::Gap;
use crate::ts::discover::{Package, Workspace};
use crate::whole_app::EntryPoint;

const COMMAND: [Family; 3] = [Family::Command, Family::Flag, Family::Env];

const SCRIPT_GROUPS: [&str; 2] = ["console_scripts", "gui_scripts"];

const TEST_DIRS: [&str; 3] = ["tests", "test", "testing"];

#[derive(Default)]
pub(in crate::obligations) struct Entries {
    pub files: Vec<String>,
    pub gaps: Vec<Gap>,
    pub cli: bool,
}

struct Spec {
    field: String,
    site: String,
    text: String,
}

struct Script {
    field: String,
    site: String,
    path: String,
}

struct Collect<'a> {
    root: &'a Path,
    package: &'a Package,
    scripts: Vec<Script>,
    specs: Vec<Spec>,
    gaps: Vec<Gap>,
}

pub(in crate::obligations) fn entries(
    root: &Path,
    workspace: &Workspace,
    files: &[String],
    declared: &[EntryPoint],
) -> Entries {
    let mut out = Entries::default();
    let mut read = BTreeSet::new();
    for package in &workspace.packages {
        let mut collect = Collect {
            root,
            package,
            scripts: Vec::new(),
            specs: Vec::new(),
            gaps: Vec::new(),
        };
        collect.setup_py();
        collect.setup_cfg();
        collect.pyproject();
        if package.dir.is_empty() && crate::obligations::stays_inside(root, "pyproject.toml") {
            for entry in declared
                .iter()
                .filter(|e| e.evidence == "pyproject.toml scripts")
            {
                let name = entry.name.as_deref().unwrap_or("");
                let site = format!("pyproject.toml:{}", line_with(root, "pyproject.toml", name));
                if entry.path.is_empty() {
                    collect.gaps.push(Gap {
                        families: COMMAND.to_vec(),
                        site,
                        reason: format!(
                            "`[project.scripts]` entry `{name}` is not a string: its target is not known"
                        ),
                    });
                    continue;
                }
                collect.specs.push(Spec {
                    field: String::from("`[project.scripts]`"),
                    site,
                    text: format!("{name} = {}", entry.path),
                });
            }
        }
        out.cli |= !(collect.scripts.is_empty() && collect.specs.is_empty());
        out.cli |= !collect.gaps.is_empty();
        collect.resolve(&mut read);
        out.gaps.extend(collect.gaps);
    }
    for file in shebang_scripts(root, files) {
        out.cli = true;
        read.insert(file);
    }
    out.files = read.into_iter().collect();
    out
}

impl Collect<'_> {
    fn path(&self, name: &str) -> String {
        if self.package.dir.is_empty() {
            name.to_string()
        } else {
            format!("{}/{name}", self.package.dir)
        }
    }

    fn gap(&mut self, site: String, reason: String) {
        self.gaps.push(Gap {
            families: COMMAND.to_vec(),
            site,
            reason,
        });
    }

    fn source(&mut self, manifest: &str) -> Option<String> {
        if !crate::obligations::stays_inside(self.root, manifest) {
            self.gap(
                format!("{manifest}:1"),
                format!(
                    "`{manifest}` is a link that leaves the repository: the commands it declares are not read"
                ),
            );
            return None;
        }
        std::fs::read_to_string(self.root.join(manifest)).ok()
    }

    fn setup_py(&mut self) {
        let manifest = self.path("setup.py");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        let language = tree_sitter_python::LANGUAGE.into();
        let Some(tree) = syntax::parse(&language, &source) else {
            return;
        };
        let mut calls = Vec::new();
        syntax::walk(tree.root_node(), |node| {
            if node.kind() == "call"
                && node.child_by_field_name("function").is_some_and(|f| {
                    let callee = text(f, &source);
                    callee == "setup" || callee.ends_with(".setup")
                })
            {
                calls.push(node);
            }
        });
        for call in calls {
            self.setup_call(&manifest, call, &source);
        }
    }

    fn setup_call(&mut self, manifest: &str, call: Node, source: &str) {
        let args = Args::read(call, source);
        let at = |node: Node| format!("{manifest}:{}", line(node));
        if args.splat
            && (args.keyword("scripts").is_none() || args.keyword("entry_points").is_none())
        {
            self.gap(
                at(call),
                String::from(
                    "setup() takes *args or **kwargs: the scripts and entry points it declares are not known",
                ),
            );
        }
        if let Some(value) = args.keyword("scripts") {
            match literal_strings(value, source) {
                Some(paths) => {
                    for path in paths {
                        self.scripts.push(Script {
                            field: String::from("setup() `scripts`"),
                            site: at(value),
                            path,
                        });
                    }
                }
                None => self.gap(
                    at(value),
                    String::from(
                        "setup() `scripts` is not a list of string literals: the scripts it installs are not known",
                    ),
                ),
            }
        }
        if let Some(value) = args.keyword("entry_points") {
            self.entry_points(manifest, value, source);
        }
    }

    fn entry_points(&mut self, manifest: &str, value: Node, source: &str) {
        let at = |node: Node| format!("{manifest}:{}", line(node));
        const NOT_LITERAL: &str =
            "setup() `entry_points` is not a literal: the commands it declares are not known";
        if let Some(ini) = literal_string(value, source) {
            let base = line(value);
            for entry in ini_entries(&ini) {
                if entry.section == "console_scripts" || entry.section == "gui_scripts" {
                    for (spec, offset) in entry.values {
                        self.specs.push(Spec {
                            field: format!("setup() `entry_points` `{}`", entry.section),
                            site: format!(
                                "{manifest}:{}",
                                (base + entry.line + offset).saturating_sub(2)
                            ),
                            text: format!("{} = {spec}", entry.key),
                        });
                    }
                }
            }
            return;
        }
        if value.kind() != "dictionary" {
            self.gap(at(value), String::from(NOT_LITERAL));
            return;
        }
        for pair in named_children(value) {
            match pair.kind() {
                "comment" => {}
                "pair" => {
                    let (Some(k), Some(v)) = (
                        pair.child_by_field_name("key"),
                        pair.child_by_field_name("value"),
                    ) else {
                        continue;
                    };
                    let Some(group) = literal_string(k, source) else {
                        self.gap(at(pair), String::from(NOT_LITERAL));
                        continue;
                    };
                    if !SCRIPT_GROUPS.contains(&group.as_str()) {
                        continue;
                    }
                    match literal_strings(v, source) {
                        Some(specs) => {
                            for spec in specs {
                                self.specs.push(Spec {
                                    field: format!("setup() `entry_points` `{group}`"),
                                    site: at(v),
                                    text: spec,
                                });
                            }
                        }
                        None => self.gap(
                            at(v),
                            format!(
                                "setup() `entry_points` `{group}` is not a list of string literals: the commands it declares are not known"
                            ),
                        ),
                    }
                }
                _ => self.gap(at(pair), String::from(NOT_LITERAL)),
            }
        }
    }

    fn setup_cfg(&mut self) {
        let manifest = self.path("setup.cfg");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        for entry in ini_entries(&source) {
            let site = format!("{manifest}:{}", entry.line);
            let script_list = entry.section == "options" && entry.key == "scripts";
            let entry_list = entry.section == "options.entry_points"
                && SCRIPT_GROUPS.contains(&entry.key.as_str());
            if !(script_list || entry_list) {
                continue;
            }
            let field = if script_list {
                String::from("setup.cfg `[options] scripts`")
            } else {
                format!("setup.cfg `[options.entry_points] {}`", entry.key)
            };
            let joined: Vec<&str> = entry.values.iter().map(|(v, _)| v.as_str()).collect();
            let first = joined.first().copied().unwrap_or("");
            if first.starts_with("file:") || first.starts_with("attr:") {
                self.gap(
                    site,
                    format!("{field} is read from `{first}`: what it declares is not known"),
                );
                continue;
            }
            for (value, offset) in &entry.values {
                let at = format!("{manifest}:{}", entry.line + offset - 1);
                if script_list {
                    for path in value.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        self.scripts.push(Script {
                            field: field.clone(),
                            site: at.clone(),
                            path: path.to_string(),
                        });
                    }
                } else {
                    self.specs.push(Spec {
                        field: field.clone(),
                        site: at,
                        text: value.clone(),
                    });
                }
            }
        }
    }

    fn pyproject(&mut self) {
        let manifest = self.path("pyproject.toml");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        let source = crate::lang::without_bom(&source);
        let Ok(doc) = source.parse::<toml_edit::DocumentMut>() else {
            return;
        };
        let at = |key: &str| format!("{manifest}:{}", key_line(source, key));
        if let Some(files) = doc
            .get("tool")
            .and_then(|t| t.get("setuptools"))
            .and_then(|s| s.get("script-files"))
        {
            let field = String::from("`[tool.setuptools] script-files`");
            match files.as_array() {
                Some(list) => {
                    for item in list.iter() {
                        match item.as_str() {
                            Some(path) => self.scripts.push(Script {
                                field: field.clone(),
                                site: at("script-files"),
                                path: path.to_string(),
                            }),
                            None => self.gap(
                                at("script-files"),
                                format!("{field} holds a value that is not a string: the scripts it installs are not known"),
                            ),
                        }
                    }
                }
                None => self.gap(
                    at("script-files"),
                    format!(
                        "{field} is not a list of strings: the scripts it installs are not known"
                    ),
                ),
            }
        }
        let project = doc.get("project");
        let groups = [
            (
                "`[project.entry-points.console_scripts]`",
                project
                    .and_then(|p| p.get("entry-points"))
                    .and_then(|e| e.get("console_scripts")),
            ),
            (
                "`[project.entry-points.gui_scripts]`",
                project
                    .and_then(|p| p.get("entry-points"))
                    .and_then(|e| e.get("gui_scripts")),
            ),
            (
                "`[project.gui-scripts]`",
                project.and_then(|p| p.get("gui-scripts")),
            ),
        ];
        for (field, table) in groups {
            let Some(table) = table else {
                continue;
            };
            let Some(table) = table.as_table_like() else {
                self.gap(
                    at(field.trim_matches(['`', '[', ']'])),
                    format!("{field} is not a table: the commands it declares are not known"),
                );
                continue;
            };
            for (name, target) in table.iter() {
                match target.as_str() {
                    Some(target) => self.specs.push(Spec {
                        field: field.to_string(),
                        site: at(name),
                        text: format!("{name} = {target}"),
                    }),
                    None => self.gap(
                        at(name),
                        format!("{field} entry `{name}` is not a string: its target is not known"),
                    ),
                }
            }
        }
    }

    fn resolve(&mut self, read: &mut BTreeSet<String>) {
        for script in std::mem::take(&mut self.scripts) {
            let Script {
                field,
                site,
                path: written,
            } = script;
            let inside = repo_path(&self.package.dir, &written)
                .filter(|path| crate::obligations::stays_inside(self.root, path));
            let Some(path) = inside else {
                self.gap(
                    site,
                    format!(
                        "{field} lists `{written}`, which is outside the repository: it is not read"
                    ),
                );
                continue;
            };
            if !self.root.join(&path).is_file() {
                self.gap(
                    site,
                    format!("{field} lists `{path}`, which is not in the repository: the command it installs is not read"),
                );
            } else if path.ends_with(".py")
                || path.ends_with(".pyw")
                || python_shebang(self.root, &path)
            {
                read.insert(path);
            } else {
                self.gap(
                    site,
                    format!("{field} lists `{path}`, which is not Python: the commands, flags and environment variables it reads are not read"),
                );
            }
        }
        for spec in std::mem::take(&mut self.specs) {
            let Spec { field, site, text } = spec;
            let Some((name, target)) = text.split_once('=') else {
                self.gap(
                    site,
                    format!("{field} entry `{text}` is not `name = module:attribute`: its target is not known"),
                );
                continue;
            };
            let (name, target) = (name.trim(), target.trim());
            let module = target
                .split(['[', ' ', '\t'])
                .next()
                .unwrap_or("")
                .split(':')
                .next()
                .unwrap_or("");
            let valid = !module.is_empty()
                && module.split('.').all(|part| {
                    part.chars()
                        .next()
                        .is_some_and(|c| c.is_alphabetic() || c == '_')
                        && part.chars().all(|c| c.is_alphanumeric() || c == '_')
                });
            if !valid {
                self.gap(
                    site,
                    format!("{field} entry `{name}` points at `{target}`, which is not a module path: its target is not known"),
                );
                continue;
            }
            match self.module_file(module) {
                Some(file) => {
                    read.insert(file);
                }
                None => self.gap(
                    site,
                    format!("{field} entry `{name}` points at `{target}`, whose module `{module}` is not in the repository"),
                ),
            }
        }
    }

    fn module_file(&self, module: &str) -> Option<String> {
        let relative = module.replace('.', "/");
        let bases: BTreeSet<&str> = [self.package.src_root.as_str(), self.package.dir.as_str()]
            .into_iter()
            .collect();
        bases.into_iter().find_map(|base| {
            let base = if base.is_empty() {
                relative.clone()
            } else {
                format!("{base}/{relative}")
            };
            [format!("{base}.py"), format!("{base}/__init__.py")]
                .into_iter()
                .find(|candidate| {
                    self.root.join(candidate).is_file()
                        && crate::obligations::stays_inside(self.root, candidate)
                })
        })
    }
}

struct IniEntry {
    section: String,
    key: String,
    line: u32,
    values: Vec<(String, u32)>,
}

fn ini_entries(source: &str) -> Vec<IniEntry> {
    let mut out: Vec<IniEntry> = Vec::new();
    let mut section = String::new();
    let mut open = false;
    for (i, raw) in source.lines().enumerate() {
        let number = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with(['#', ';']) {
            continue;
        }
        let indented = raw.starts_with([' ', '\t']);
        if indented && open {
            if let Some(entry) = out.last_mut() {
                let offset = number.saturating_sub(entry.line) + 1;
                entry.values.push((trimmed.to_string(), offset));
            }
            continue;
        }
        if let Some(name) = trimmed.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            section = name.trim().to_string();
            open = false;
            continue;
        }
        let Some(split) = trimmed.find(['=', ':']) else {
            open = false;
            continue;
        };
        let key = trimmed[..split].trim().to_lowercase();
        let value = trimmed[split + 1..].trim();
        let mut values = Vec::new();
        if !value.is_empty() {
            values.push((value.to_string(), 1));
        }
        out.push(IniEntry {
            section: section.clone(),
            key,
            line: number,
            values,
        });
        open = true;
    }
    out
}

fn key_line(source: &str, key: &str) -> usize {
    let assigns = |l: &str| {
        let l = l.trim_start().trim_start_matches(['"', '\'']);
        l.strip_prefix(key).is_some_and(|rest| {
            rest.trim_start_matches(['"', '\''])
                .trim_start()
                .starts_with('=')
        })
    };
    source
        .lines()
        .position(assigns)
        .or_else(|| source.lines().position(|l| l.contains(key)))
        .map_or(1, |i| i + 1)
}

fn line_with(root: &Path, file: &str, key: &str) -> usize {
    crate::obligations::read_inside(root, file).map_or(1, |t| key_line(&t, key))
}

fn repo_path(dir: &str, written: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for component in Path::new(written).components() {
        match component {
            Component::Normal(name) => parts.push(name.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.join("/"))
}

fn python_shebang(root: &Path, path: &str) -> bool {
    let Ok(file) = std::fs::File::open(root.join(path)) else {
        return false;
    };
    let mut head = Vec::new();
    if file.take(256).read_to_end(&mut head).is_err() {
        return false;
    }
    let first = head.split(|b| *b == b'\n').next().unwrap_or_default();
    let first = String::from_utf8_lossy(first);
    first.starts_with("#!")
        && first
            .split(['/', ' ', '\t'])
            .any(|word| word.trim().starts_with("python"))
}

fn shebang_scripts(root: &Path, files: &[String]) -> Vec<String> {
    let skip = crate::lang::python::SKIP_DIRS;
    files
        .iter()
        .filter(|path| {
            let mut parts: Vec<&str> = path.split('/').collect();
            let name = parts.pop().unwrap_or("");
            !name.contains('.')
                && !parts
                    .iter()
                    .any(|dir| skip.contains(dir) || TEST_DIRS.contains(dir))
        })
        .filter(|path| python_shebang(root, path))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_values_continue_on_indented_lines_and_keys_are_lowercased() {
        let entries = ini_entries(
            "[options]\nScripts = bin/a, bin/b\n\n[options.entry_points]\n# command\nconsole_scripts =\n    x = pkg.cli:main\n\ty = pkg.other:run\nother: z\n",
        );
        type Shown<'a> = (&'a str, &'a str, u32, Vec<(&'a str, u32)>);
        let shown: Vec<Shown> = entries
            .iter()
            .map(|e| {
                (
                    e.section.as_str(),
                    e.key.as_str(),
                    e.line,
                    e.values.iter().map(|(v, o)| (v.as_str(), *o)).collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("options", "scripts", 2, vec![("bin/a, bin/b", 1)]),
                (
                    "options.entry_points",
                    "console_scripts",
                    6,
                    vec![("x = pkg.cli:main", 2), ("y = pkg.other:run", 3)]
                ),
                ("options.entry_points", "other", 9, vec![("z", 1)]),
            ]
        );
    }

    #[test]
    fn a_script_path_is_brought_back_to_the_root_or_refused() {
        assert_eq!(repo_path("", "bin/tool").as_deref(), Some("bin/tool"));
        assert_eq!(repo_path("", "./bin//tool").as_deref(), Some("bin/tool"));
        assert_eq!(
            repo_path("sub", "bin/tool").as_deref(),
            Some("sub/bin/tool")
        );
        assert_eq!(
            repo_path("a/b", "../bin/tool").as_deref(),
            Some("a/bin/tool")
        );
        assert_eq!(
            repo_path("sub", "../sibling/t.py").as_deref(),
            Some("sibling/t.py")
        );
        assert_eq!(repo_path("sub", "/usr/bin/env"), None);
        assert_eq!(repo_path("", "/usr/bin/env"), None);
        assert_eq!(repo_path("", "../x"), None);
        assert_eq!(repo_path("sub", "../../x"), None);
        assert_eq!(repo_path("sub", "bin/../../../x"), None);
    }

    #[test]
    fn pyproject_strips_utf8_bom() {
        let scratch = crate::harness::Scratch(crate::app::temp_dir("py-manifest-bom").unwrap());
        std::fs::write(
            scratch.path().join("pyproject.toml"),
            "\u{feff}[project.gui-scripts]\napp = \"pkg.gui:main\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(scratch.path().join("pkg")).unwrap();
        std::fs::write(scratch.path().join("pkg/gui.py"), "def main():\n    pass\n").unwrap();
        let ws = Workspace {
            packages: vec![Package {
                name: "pkg".into(),
                dir: "".into(),
                src_root: "".into(),
                deps: Vec::new(),
                dev_deps: Vec::new(),
                namespaces: Vec::new(),
            }],
            files: Vec::new(),
        };
        let found = entries(
            scratch.path(),
            &ws,
            &["pyproject.toml".into(), "pkg/gui.py".into()],
            &[],
        );
        assert_eq!(found.files, vec!["pkg/gui.py"]);
    }
}
