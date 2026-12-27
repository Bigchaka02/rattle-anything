use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

mod exports;
mod source;

pub use source::as_rust;

pub const PORT: &str = "src/port.rt";
pub const RUST_COPY: &str = "src/port.rs";
pub(crate) const CALLS: &str = "RATTLE_ANYTHING_CALLS";
const ENGINE: &str = ".rattle-anything/engine.json";

pub const DIALECT: &str = "#![dialect(Rust)]";
pub const GENERATED: &str = "// Generated from the `.rt` file beside it: edit that one.";

const WIRE_RS: &str = include_str!("rattle/wire.rs.in");
const WIRE_JSON_RS: &str = include_str!("rattle/wire_json.rs.in");
const WIRE_NUM_RS: &str = include_str!("rattle/wire_num.rs.in");
const WIRE_JS_RS: &str = include_str!("rattle/wire_js.rs.in");
const JSON_RS: &str = include_str!("rattle/json.rs.in");

const LIBRARY: [&str; 7] = ["core", "os", "access", "heap", "global", "alloc", "std"];

pub fn port_text(rust: &str) -> String {
    format!("{DIALECT}\n{rust}")
}

pub fn has_port(crate_dir: &Path) -> bool {
    crate_dir.join(PORT).is_file()
}

pub fn port_name(crate_dir: &Path) -> &'static str {
    if has_port(crate_dir) { PORT } else { RUST_COPY }
}

pub fn port_path(crate_dir: &Path) -> PathBuf {
    crate_dir.join(port_name(crate_dir))
}

fn copy_of(text: &str) -> String {
    let rust = as_rust(text);
    let body = rust.strip_prefix(GENERATED).unwrap_or(&rust);
    format!("{GENERATED} {}{body}", checksum(body))
}

fn checksum(body: &str) -> String {
    let hash = Sha256::digest(body.replace("\r\n", "\n"));
    hash[..4].iter().map(|b| format!("{b:02x}")).collect()
}

fn marked(copy: &str) -> Option<(&str, &str)> {
    let rest = copy.strip_prefix(GENERATED)?;
    let end = rest.find('\n').unwrap_or(rest.len());
    Some((rest[..end].trim(), &rest[end..]))
}

pub fn sync(crate_dir: &Path) -> Result<()> {
    if !has_port(crate_dir) {
        return Ok(());
    }
    for path in files_with(&crate_dir.join("src"), "rt")? {
        let copy = path.with_extension("rs");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        ensure!(
            text.lines().next() == Some(DIALECT),
            "{} has to start with the line `{DIALECT}`, so that rustc can check its Rust copy",
            path.display()
        );
        match std::fs::read_to_string(&copy) {
            Ok(on_disk) => {
                let Some((mark, body)) = marked(&on_disk) else {
                    bail!(
                        "{} was written by hand, and {} would overwrite it: keep one of the two",
                        copy.display(),
                        path.display()
                    );
                };
                ensure!(
                    mark == checksum(body),
                    "{} was edited, but it is generated from {}: make the change there, then \
                     delete the copy",
                    copy.display(),
                    path.display()
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("reading {}", copy.display())),
        }
        crate::bridge::write_if_changed(&copy, &copy_of(&text))
            .with_context(|| format!("writing {}", copy.display()))?;
    }
    Ok(())
}

pub fn write_port(copy: impl AsRef<Path>, rust: impl AsRef<str>) -> std::io::Result<()> {
    let (copy, rust) = (copy.as_ref(), rust.as_ref());
    let port = copy.with_extension("rt");
    if !port.is_file() {
        return std::fs::write(copy, rust);
    }
    let body = marked(rust).map_or(rust, |(_, body)| body.trim_start_matches('\n'));
    let text = port_text(body);
    std::fs::write(port, &text)?;
    std::fs::write(copy, copy_of(&text))
}

pub fn keep_the_copy(crate_dir: &Path) -> Result<()> {
    if has_port(crate_dir) {
        for path in files_with(&crate_dir.join("src"), "rt")? {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn files_with(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(dir) = left.pop() {
        for entry in
            std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|it| it == extension) {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

pub fn switchable(lib: &str) -> String {
    if lib.contains(CALLS) {
        return lib.to_string();
    }
    lib.replacen("pub mod port;", &switch(), 1)
}

fn switch() -> String {
    format!(
        "#[cfg(not(rattle))]\n#[rustfmt::skip]\npub mod port;\n\
         #[cfg(rattle)]\npub mod port {{\n    include!(env!(\"{CALLS}\"));\n}}"
    )
}

fn packed(text: &str) -> String {
    text.split_whitespace().collect()
}

fn bindings(crate_dir: &Path) -> Result<String> {
    let path = crate_dir.join("src/lib.rs");
    let lib =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(
        packed(&lib).contains(&packed(&switch())),
        "{} always takes the Rust copy of the port, so a Rattle build would not be called: run \
         `rattle-anything refresh {}`",
        path.display(),
        crate::app::cli_path(crate_dir)
    );
    Ok(lib)
}

pub fn refused(crate_dir: &Path) -> Result<Vec<String>> {
    if !has_port(crate_dir) {
        return Ok(Vec::new());
    }
    let lib = std::fs::read_to_string(crate_dir.join("src/lib.rs"))?;
    Ok(exports::Port::read(&crate_dir.join(RUST_COPY))?.refused(&lib))
}

pub(crate) fn is_switch(code: &str, end: usize) -> bool {
    let after: String = code[end..].chars().take(80).collect();
    packed(&code[..end]).ends_with("#[cfg(rattle)]pubmodport{include!(")
        && packed(&after).starts_with("env!(\"\"));}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolchain {
    pub home: PathBuf,
    pub compiler: PathBuf,
}

pub const NO_TOOLCHAIN: &str = "no Rattle compiler: set RATTLE_HOME to the `rattle/` folder of a \
     checkout of https://github.com/anthropics/rattle whose compiler is built";

pub fn source_name(crate_dir: &Path) -> &'static str {
    if has_port(crate_dir) { PORT } else { RUST_COPY }
}

pub fn read_port(file: &Path) -> std::io::Result<String> {
    let text = std::fs::read_to_string(file)?;
    Ok(if file.extension().is_some_and(|it| it == "rt") {
        source::as_rust(&text)
    } else {
        text
    })
}

pub fn is_wanted() -> bool {
    std::env::var_os("RATTLE_HOME").is_some_and(|it| !it.is_empty())
}

impl Toolchain {
    pub fn is_first_stage(&self) -> bool {
        self.compiler
            .file_name()
            .is_some_and(|it| it == "bootstrap")
    }
}

pub fn toolchain() -> Result<Option<Toolchain>> {
    let Some(home) = std::env::var_os("RATTLE_HOME").filter(|it| !it.is_empty()) else {
        return Ok(None);
    };
    let home = PathBuf::from(home);
    let compiler = std::env::var_os("RATTLE")
        .filter(|it| !it.is_empty())
        .map_or_else(
            || {
                let finished = home.join("build/rattle");
                let first = home.join("build/stage1/bootstrap");
                if !finished.is_file() && first.is_file() {
                    first
                } else {
                    finished
                }
            },
            PathBuf::from,
        );
    ensure!(
        cfg!(all(target_os = "linux", target_arch = "x86_64")),
        "RATTLE_HOME is set, but Rattle only targets x86-64 Linux: unset it to build with rustc"
    );
    #[cfg(target_arch = "x86_64")]
    ensure!(
        std::is_x86_feature_detected!("avx2"),
        "RATTLE_HOME is set, but this processor lacks AVX2, which Rattle's code uses: unset it to \
         build with rustc"
    );
    ensure!(
        home.join("library/std/src/lib.rt").is_file(),
        "RATTLE_HOME is {}, which has no library/std: name the `rattle/` folder of the checkout",
        home.display()
    );
    ensure!(
        compiler.is_file(),
        "no compiler at {}: build one as docs/rattle-compiler.md says, or set RATTLE",
        compiler.display()
    );
    Ok(Some(Toolchain { home, compiler }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    O3,
    Dev,
    Baseline,
}

impl Level {
    fn chosen(tools: &Toolchain) -> Result<Self> {
        let level = match std::env::var("RATTLE_OPT").as_deref() {
            Err(_) | Ok("") if tools.is_first_stage() => Self::Baseline,
            Err(_) | Ok("" | "O3") => Self::O3,
            Ok("dev") => Self::Dev,
            Ok("baseline") => Self::Baseline,
            Ok(other) => bail!("RATTLE_OPT is `{other}`: use O3, dev or baseline"),
        };
        ensure!(
            level == Self::Baseline || !tools.is_first_stage(),
            "RATTLE_OPT is `{}`, but {} is Rattle's first stage, which has no optimizer: unset it",
            level.name(),
            tools.compiler.display()
        );
        Ok(level)
    }

    fn name(self) -> &'static str {
        match self {
            Self::O3 => "O3",
            Self::Dev => "dev",
            Self::Baseline => "baseline",
        }
    }
}

struct Unit {
    name: String,
    root: PathBuf,
    uses: Vec<String>,
}

impl Toolchain {
    fn step(&self, step: &str, name: &str, output: &Path) -> Command {
        let mut cmd = Command::new(&self.compiler);
        cmd.arg(step)
            .args(["--library-crates", &LIBRARY.join(","), "--crate-name", name])
            .arg("--output")
            .arg(output);
        cmd
    }

    fn source_step(&self, step: &str, unit: &Unit, dir: &Path) -> Command {
        let file = |name: &str, kind: &str| dir.join(format!("{name}.{kind}"));
        let mut cmd = self.step(step, &unit.name, &file(&unit.name, step));
        for used in &unit.uses {
            cmd.arg("--interface").arg(file(used, "interface"));
            cmd.arg("--codegen-interface").arg(file(used, "rtc"));
        }
        cmd.arg(&unit.root);
        cmd
    }

    fn interfaces(&self, unit: &Unit, dir: &Path) -> Result<()> {
        let mut cmd = self.source_step("interface", unit, dir);
        cmd.arg("--codegen-output")
            .arg(dir.join(format!("{}.rtc", unit.name)));
        run(&mut cmd, "interface")
    }

    fn code(&self, unit: &Unit, dir: &Path, level: Level) -> Result<()> {
        if level == Level::Baseline {
            let mut cmd = self.source_step("object", unit, dir);
            return run(cmd.arg("--baseline"), "object");
        }
        run(&mut self.source_step("bodies", unit, dir), "bodies")
    }

    fn optimize(&self, name: &str, below: &[&str], dir: &Path, level: Level) -> Result<()> {
        if level == Level::Baseline {
            return Ok(());
        }
        let bodies = |name: &str| dir.join(format!("{name}.bodies"));
        let mut cmd = self.step("object", name, &dir.join(format!("{name}.object")));
        if level == Level::O3 {
            cmd.arg("-O3");
        }
        cmd.arg(bodies(name)).args(below.iter().map(|n| bodies(n)));
        run(&mut cmd, "object")
    }

    fn library(&self, level: Level) -> Result<PathBuf> {
        let mut hash = Sha256::new();
        hash.update(std::fs::read(&self.compiler)?);
        hash.update(self.home.as_os_str().as_encoded_bytes());
        hash.update(JSON_RS);
        for file in files_with(&self.home.join("library"), "rt")? {
            let about = std::fs::metadata(&file)?;
            hash.update(file.as_os_str().as_encoded_bytes());
            hash.update(about.len().to_le_bytes());
            let since = about.modified()?.duration_since(std::time::UNIX_EPOCH)?;
            hash.update(since.as_nanos().to_le_bytes());
        }
        let key: String = hash.finalize()[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let shared = crate::cache::user_cache().join("rattle-anything/library");
        let done = shared.join(format!("{key}-{}", level.name()));
        if done.is_dir() {
            return Ok(done);
        }
        eprintln!(
            "Compiling Rattle's standard library once for this compiler. This takes a while."
        );
        std::fs::create_dir_all(&shared)?;
        let work = shared.join(format!("{key}-{}.{}", level.name(), std::process::id()));
        std::fs::create_dir_all(&work)?;
        let compiled = self.compile_library(&work, level);
        let installed = compiled.and_then(|()| match std::fs::rename(&work, &done) {
            Err(e) if !done.is_dir() => {
                Err(e).with_context(|| format!("installing {}", done.display()))
            }
            _ => Ok(()),
        });
        let _ = std::fs::remove_dir_all(&work);
        installed.map(|()| done)
    }

    fn compile_library(&self, work: &Path, level: Level) -> Result<()> {
        let mut units = Vec::new();
        for name in LIBRARY {
            let folder = self.home.join("library").join(name);
            let mut uses = uses(&std::fs::read_to_string(folder.join("BUILD.bazel"))?);
            if name != "core" {
                uses.insert(0, "core".to_string());
            }
            units.push(Unit {
                name: name.to_string(),
                root: folder.join("src/lib.rt"),
                uses,
            });
        }
        let json = work.join("serde_json/src/lib.rs");
        std::fs::create_dir_all(json.parent().context("no parent")?)?;
        std::fs::write(&json, JSON_RS)?;
        units.push(Unit {
            name: "serde_json".to_string(),
            root: json,
            uses: vec!["core".to_string(), "std".to_string()],
        });
        let names: Vec<&str> = units.iter().map(|unit| unit.name.as_str()).collect();
        std::thread::scope(|scope| {
            let mut jobs = Vec::new();
            for unit in &units {
                jobs.push(scope.spawn(move || self.code(unit, work, level)));
                self.interfaces(unit, work)?;
            }
            all(jobs)
        })?;
        std::thread::scope(|scope| {
            let jobs = names.iter().enumerate().map(|(i, name)| {
                let below = &names[..i];
                scope.spawn(move || self.optimize(name, below, work, level))
            });
            all(jobs.collect())
        })
    }
}

fn all(jobs: Vec<std::thread::ScopedJoinHandle<'_, Result<()>>>) -> Result<()> {
    jobs.into_iter()
        .try_for_each(|job| job.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
}

fn uses(bazel: &str) -> Vec<String> {
    let deps = bazel
        .split_once("deps = [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(deps, _)| deps);
    LIBRARY
        .iter()
        .filter(|name| deps.contains(&format!("\"//library/{name}\"")))
        .map(|name| (*name).to_string())
        .collect()
}

fn run(cmd: &mut Command, step: &str) -> Result<()> {
    let output = cmd
        .output()
        .with_context(|| format!("running {}", cmd.get_program().to_string_lossy()))?;
    if output.status.success() {
        return Ok(());
    }
    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    bail!("rattle {step} failed ({}):\n{}", output.status, text.trim())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub fn engine(crate_dir: &Path) -> Option<Engine> {
    let text = std::fs::read(crate_dir.join(ENGINE)).ok()?;
    has_port(crate_dir)
        .then(|| serde_json::from_slice(&text).ok())
        .flatten()
}

pub fn is_joined(crate_dir: &Path) -> bool {
    engine(crate_dir).is_some_and(|it| it.level.is_some())
}

pub fn gate_note(crate_dir: &Path) -> Option<String> {
    let engine = engine(crate_dir)?;
    Some(match engine.level {
        Some(level) => format!(
            "Rattle compiled this port ({level}{}). A library that other languages load is linked \
             unproved: no contract is checked, and Rattle does not promise that such a build is \
             memory safe",
            if level == Level::Baseline.name() {
                ", without its optimizer, so don't judge its speed"
            } else {
                ""
            }
        ),
        None => format!(
            "rustc compiled this port, not Rattle: {}",
            engine.reason.as_deref().unwrap_or(NO_TOOLCHAIN)
        ),
    })
}

pub struct Build {
    tools: Toolchain,
    level: Level,
    dir: PathBuf,
    name: String,
    objects: Vec<PathBuf>,
}

pub fn start(crate_dir: &Path, target: &Path, lib: &str) -> Result<(Command, Option<Build>)> {
    let mut cmd = Command::new("cargo");
    let manifest = crate_dir.join("Cargo.toml");
    let tools = if has_port(crate_dir) {
        toolchain()?
    } else {
        None
    };
    let Some(tools) = tools else {
        cmd.args(["build", "--release", "--manifest-path"])
            .arg(manifest)
            .env("CARGO_TARGET_DIR", target);
        return Ok((cmd, None));
    };
    let bindings = bindings(crate_dir)?;
    let build = Build::new(tools, crate_dir, &bindings, target, lib)?;
    cmd.args(["rustc", "--release", "--lib", "--manifest-path"])
        .arg(manifest)
        .env("CARGO_TARGET_DIR", target)
        .env(CALLS, build.dir.join("calls.rs"));
    Ok((cmd, Some(build)))
}

impl Build {
    fn new(
        tools: Toolchain,
        crate_dir: &Path,
        bindings: &str,
        target: &Path,
        lib: &str,
    ) -> Result<Self> {
        let port = exports::Port::read(&crate_dir.join(RUST_COPY))?;
        let refused = port.refused(bindings);
        ensure!(refused.is_empty(), "{}", advice(&refused));
        let level = Level::chosen(&tools)?;
        let library = tools.library(level)?;
        let dir = target.join("rattle").join(lib);
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(dir.join("src"))?;

        let mut helpers = Vec::new();
        for helper in exports::HELPERS {
            if port.names(helper) && crate_dir.join(format!("src/{helper}.rs")).is_file() {
                helpers.push(helper);
            }
        }
        let mut wire = WIRE_RS.to_string();
        if port.names("serde_json") {
            wire.push_str(WIRE_JSON_RS);
        }
        if helpers.contains(&"pynum") {
            wire.push_str(WIRE_NUM_RS);
        }
        if helpers.contains(&"js") {
            wire.push_str(WIRE_JS_RS);
        }
        std::fs::write(dir.join("calls.rs"), port.calls(lib, &wire))?;
        stage(crate_dir, &dir, &helpers)?;
        std::fs::write(dir.join("src/lib.rt"), port.exports(lib, &helpers))?;
        std::fs::write(dir.join("src/wire.rs"), wire)?;

        for entry in std::fs::read_dir(&library)? {
            let path = entry?.path();
            if let (true, Some(name)) = (path.is_file(), path.file_name()) {
                std::os::unix::fs::symlink(&path, dir.join(name))?;
            }
        }
        let below: Vec<&str> = LIBRARY.iter().copied().chain(["serde_json"]).collect();
        let unit = Unit {
            name: lib.to_string(),
            root: dir.join("src/lib.rt"),
            uses: vec!["core".into(), "std".into(), "serde_json".into()],
        };
        tools
            .code(&unit, &dir, level)
            .and_then(|()| tools.optimize(lib, &below, &dir, level))
            .map_err(|e| {
                let staged = format!("{}/", dir.display());
                anyhow!(format!("{e:#}").replace(&staged, ""))
                    .context("src/port.rt does not compile with Rattle")
            })?;
        let mut objects: Vec<PathBuf> = below
            .iter()
            .map(|name| dir.join(format!("{name}.object")))
            .collect();
        objects.push(dir.join(format!("{lib}.object")));

        let imports = dir.join("imports.o");
        run(
            tools.step("imports", lib, &imports).args(&objects),
            "imports",
        )?;
        Ok(Self {
            tools,
            level,
            dir,
            name: lib.to_string(),
            objects,
        })
    }

    pub fn rustc_args(&self, cmd: &mut Command) {
        cmd.args(["--", "--cfg", "rattle", "-Clink-arg=-Wl,-z,nodelete"])
            .arg(format!(
                "-Clink-arg={}",
                self.dir.join("imports.o").display()
            ));
    }

    fn join(&self, image: &Path) -> Result<()> {
        let joined = self.dir.join("joined");
        let mut cmd = self.tools.step("link", &self.name, &joined);
        cmd.arg("--unproved").arg("--image").arg(image);
        run(cmd.args(&self.objects), "link")?;
        let beside = image.with_extension("joined");
        std::fs::copy(&joined, &beside)
            .and_then(|_| std::fs::rename(&beside, image))
            .with_context(|| format!("installing {}", image.display()))
    }
}

pub fn finish(crate_dir: &Path, build: Option<&Build>, library: &Path) -> Result<()> {
    let Some(build) = build else {
        return only_rustc(crate_dir, NO_TOOLCHAIN);
    };
    build.join(library)?;
    let engine = Engine {
        name: "rattle".into(),
        level: Some(build.level.name().into()),
        reason: None,
    };
    record(crate_dir, &engine)
}

pub fn warn_of_rustc(crate_dir: &Path, reason: &str) {
    if has_port(crate_dir) {
        eprintln!("warning: rustc compiled the port, not Rattle ({reason})");
    }
}

pub fn only_rustc(crate_dir: &Path, reason: &str) -> Result<()> {
    if !has_port(crate_dir) {
        return Ok(());
    }
    warn_of_rustc(crate_dir, reason);
    let engine = Engine {
        name: "rustc".into(),
        level: None,
        reason: Some(reason.into()),
    };
    record(crate_dir, &engine)
}

pub fn advice(refused: &[String]) -> String {
    format!(
        "Rattle can't be called for {}. Use owned numbers, strings, collections or \
         `serde_json::Value` in src/port.rt, keep the function in the original (`bridge --keep`), \
         or build with rustc",
        refused.join("; ")
    )
}

fn record(crate_dir: &Path, engine: &Engine) -> Result<()> {
    let path = crate_dir.join(ENGINE);
    std::fs::create_dir_all(path.parent().context("no parent")?)?;
    std::fs::write(path, serde_json::to_string_pretty(engine)? + "\n")?;
    Ok(())
}

fn stage(crate_dir: &Path, dir: &Path, helpers: &[&str]) -> Result<()> {
    let src = crate_dir.join("src");
    let mut files = vec![crate_dir.join(PORT)];
    if src.join("port").is_dir() {
        files.extend(files_with(&src.join("port"), "rt")?);
        files.extend(
            files_with(&src.join("port"), "rs")?
                .into_iter()
                .filter(|path| !path.with_extension("rt").exists()),
        );
    }
    for helper in helpers {
        let file = src.join(format!("{helper}.rs"));
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        std::fs::write(
            dir.join("src").join(format!("{helper}.rs")),
            source::without_serde(&text)?,
        )?;
    }
    for file in files {
        let to = dir.join("src").join(file.strip_prefix(&src)?);
        std::fs::create_dir_all(to.parent().context("no parent")?)?;
        std::fs::copy(&file, &to).with_context(|| format!("copying {}", file.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rust_copy_follows_the_port_and_never_replaces_handwritten_rust() {
        let dir = crate::app::temp_dir("rattle-sync").unwrap();
        std::fs::create_dir_all(dir.join("src/port")).unwrap();
        std::fs::write(dir.join(PORT), port_text("mod table;\npub fn f() {}\n")).unwrap();
        std::fs::write(
            dir.join("src/port/table.rt"),
            port_text("#[total]\npub fn t() {}\n"),
        )
        .unwrap();
        sync(&dir).unwrap();
        let copy = std::fs::read_to_string(dir.join(RUST_COPY)).unwrap();
        let (mark, body) = marked(&copy).unwrap();
        assert_eq!(body, "\nmod table;\npub fn f() {}\n");
        assert_eq!(mark, checksum(body));
        sync(&dir).unwrap();

        std::fs::write(dir.join(RUST_COPY), copy.replace("fn f()", "fn g()")).unwrap();
        let err = sync(&dir).unwrap_err().to_string();
        assert!(err.contains("was edited"), "{err}");
        assert!(dir.join("src/port/table.rs").is_file());

        std::fs::write(dir.join(RUST_COPY), "pub fn mine() {}\n").unwrap();
        let err = sync(&dir).unwrap_err().to_string();
        assert!(err.contains("written by hand"), "{err}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_js_helper_works_with_the_json_stand_in() {
        let dir = crate::app::temp_dir("rattle-json").unwrap();
        let js = source::without_serde(crate::codegen::JS_RS).unwrap();
        assert!(!js.contains("fn from_json") && js.contains("fn number_to_string"));
        assert_eq!(js.lines().count(), crate::codegen::JS_RS.lines().count());
        let more = r##"
#[test]
fn json_is_written_as_the_crate_writes_it() {
    let name = String::from("a\"\n\u{1}é");
    let units: &[u16] = &[0xd83d];
    let value = serde_json::json!({
        "name": name, "list": [1, -2.5, null, true], "nested": { "units": units, "again": name },
        "some": Some(3u8), "none": None::<i64>, "big": u64::MAX, "vec": vec!["x", "y"], "copy": &1.0f64,
    });
    assert_eq!(name.len(), 6);
    assert_eq!(
        serde_json::to_string(&value).unwrap(),
        r#"{"name":"a\"\n\u0001é","list":[1,-2.5,null,true],"nested":{"units":[55357],"again":"a\"\n\u0001é"},"some":3,"none":null,"big":18446744073709551615,"vec":["x","y"],"copy":1.0}"#
    );
    let mut map = serde_json::Map::new();
    for key in ["a", "b", "c", "d"] {
        map.insert(key.into(), serde_json::json!(key));
    }
    map.remove("a");
    assert_eq!(map.keys().cloned().collect::<String>(), "dbc");
    map.shift_remove("d");
    for (key, value) in &map {
        assert_eq!(Some(key.as_str()), value.as_str());
    }
    let mut value2 = serde_json::Value::Object(map);
    value2["e"] = serde_json::json!([]);
    assert_eq!(value2.to_string(), r#"{"b":"b","c":"c","e":[]}"#);
    assert_eq!(value["nested"]["units"][0].as_u64(), Some(55357));
    assert_eq!(string_units(&utf16_string(units)).unwrap(), units);
    assert!(is_undefined(&undefined()) && as_number(&number(f64::NAN)).unwrap().is_nan());
    let regexp = RegExp { source: "a+".into(), flags: "g".into() };
    assert_eq!(RegExp::from_value(&regexp.to_value()), Some(regexp));
}
"##;
        std::fs::write(dir.join("json.rs"), JSON_RS).unwrap();
        let idioms = include_str!("../tests/fixtures/json-idioms.rs");
        std::fs::write(dir.join("js.rs"), js + more + idioms).unwrap();
        let run = |cmd: &mut Command| {
            let out = cmd.current_dir(&dir).output().unwrap();
            let text = [out.stdout, out.stderr].concat();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&text));
        };
        let edition = "--edition=2024";
        run(Command::new("rustc")
            .args([edition, "--crate-type=rlib", "--crate-name=serde_json"])
            .arg("json.rs"));
        run(Command::new("rustc").args([
            edition,
            "--test",
            "--extern=serde_json=libserde_json.rlib",
            "js.rs",
            "-o",
            "js",
        ]));
        run(&mut Command::new(dir.join("js")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_ships_for_rattle_names_str_only_behind_a_reference() {
        fn bare(tokens: proc_macro2::TokenStream) -> Option<usize> {
            use proc_macro2::TokenTree::{Group, Ident, Punct};
            let tokens: Vec<_> = tokens.into_iter().collect();
            tokens.iter().enumerate().find_map(|(at, token)| match token {
                Group(it) => bare(it.stream()),
                Ident(it) if it == "str" => {
                    let before = |by: usize| at.checked_sub(by).map(|at| tokens[at].to_string());
                    let is_reference = before(1).is_some_and(|it| it == "&" || it == "mut")
                        || before(2).is_some_and(|it| it == "'");
                    let after = tokens.get(at + 1);
                    let is_path = matches!((after, tokens.get(at + 2)), (Some(Punct(a)), Some(Punct(b)))
                        if a.as_char() == ':' && b.as_char() == ':');
                    (!is_reference && !is_path).then(|| it.span().start().line)
                }
                _ => None,
            })
        }
        let line = |text: &str| bare(text.parse().unwrap());
        assert_eq!(line("fn a(b: &str, c: &'a str) { str::len(b) }"), None);
        assert_eq!(line("impl A<str> for B {}"), Some(1));
        assert_eq!(line("impl A for str {}"), Some(1));
        assert_eq!(line("equal! {\n str: it => 1;\n}"), Some(2));
        for (name, text) in [
            ("wire", WIRE_RS),
            ("wire_json", WIRE_JSON_RS),
            ("wire_num", WIRE_NUM_RS),
            ("wire_js", WIRE_JS_RS),
            ("json", JSON_RS),
        ] {
            assert_eq!(line(text), None, "a line of {name}.rs.in names `str`");
        }
    }

    #[test]
    fn the_library_order_reads_bazel_files() {
        let std = "rattle_library(\n    deps = [\n        \"//library/alloc\",\n        \"//library/os\",\n    ],\n)";
        assert_eq!(uses(std), ["os", "alloc"]);
        assert!(uses("rattle_library(name = \"core\")").is_empty());
    }

    #[test]
    fn bindings_switch_between_the_copy_and_the_joined_code() {
        let lib = switchable("//! x\n\npub mod port;\npub mod wire;\n");
        assert!(lib.contains("#[cfg(not(rattle))]\n#[rustfmt::skip]\npub mod port;\n"));
        assert!(lib.contains("#[cfg(rattle)]\npub mod port {\n    include!("));
        let code = lib.replace(CALLS, "");
        let end = |code: &str| code.find("include!(").unwrap() + "include!(".len();
        assert!(is_switch(&code, end(&code)));
        for other in [
            code.replace("#[cfg(rattle)]", ""),
            code.replace("cfg(rattle)", "cfg(not(rattle))"),
            code.replace("pub mod port {", "pub mod answers {"),
            code.replace("env!(\"\")", "concat!(\"\", \"\")"),
            code.replace("\"));", "\")); include!(\"\");"),
        ] {
            assert!(!is_switch(&other, end(&other)), "{other}");
        }
        assert_eq!(switchable(&lib), lib);
    }
}
