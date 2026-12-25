#![allow(dead_code)]

use std::process::Command;

fn required(runtime: &str) -> bool {
    let runtime = if runtime == "javac" { "java" } else { runtime };
    std::env::var("RATTLE_ANYTHING_REQUIRE").is_ok_and(|list| {
        list.split(',')
            .any(|r| r.trim().eq_ignore_ascii_case(runtime))
    })
}

fn runs(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn version_args(program: &str) -> &'static [&'static str] {
    match program {
        "go" => &["version"],
        "java" | "javac" | "kotlinc" => &["-version"],
        _ => &["--version"],
    }
}

fn missing(runtime: &str, why: &str) -> bool {
    assert!(
        !required(runtime),
        "{runtime} is required (RATTLE_ANYTHING_REQUIRE) but {why}"
    );
    eprintln!("skipped: {runtime} {why}");
    false
}

pub fn without_sources(cases: &str) -> String {
    regex::Regex::new(r#","from":\{[^{}]*\}"#)
        .unwrap()
        .replace_all(cases, "")
        .into_owned()
}

pub fn have(program: &str) -> bool {
    runs(program, version_args(program)) || missing(program, "was not found")
}

pub fn have_with(program: &str, args: &[&str], need: &str) -> bool {
    runs(program, args) || missing(program, need)
}

pub fn have_ruby_3() -> bool {
    have_with(
        "ruby",
        &["-e", "exit(RUBY_VERSION.to_i >= 3 ? 0 : 1)"],
        "3 or newer was not found",
    )
}

pub fn python() -> Option<&'static str> {
    if let Some(found) = ["python3", "python"]
        .into_iter()
        .find(|p| runs(p, &["--version"]))
    {
        return Some(found);
    }
    if required("python") {
        missing("python", "was not found");
    }
    missing("python3", "was not found");
    None
}

pub fn mark_built(crate_dir: &std::path::Path) {
    use rattle_anything::bridge::{Kind, Manifest};
    let manifest = Manifest::load(crate_dir).unwrap();
    let lib = manifest.lib_name();
    match manifest.kind {
        Kind::Napi => std::fs::write(crate_dir.join(format!("{lib}.node")), "").unwrap(),
        Kind::Wasm => {
            std::fs::create_dir_all(crate_dir.join("pkg")).unwrap();
            std::fs::write(crate_dir.join("pkg").join(format!("{lib}.js")), "").unwrap();
        }
        Kind::Pyo3 => {
            let package = crate_dir.join("python").join(&lib);
            std::fs::create_dir_all(&package).unwrap();
            let native = if cfg!(windows) {
                "_native.pyd"
            } else {
                "_native.abi3.so"
            };
            std::fs::write(package.join(native), "").unwrap();
        }
        Kind::Ffi if manifest.language == rattle_anything::lang::Lang::Ruby => {
            let file = rattle_anything::harness_ruby::native_file(crate_dir, &manifest);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        _ => return,
    }
    let _ = rattle_anything::built_from::record(crate_dir);
}

pub struct Scratch(pub std::path::PathBuf);

impl Scratch {
    pub fn unique(tag: &str) -> Self {
        for id in 0.. {
            let dir = std::env::temp_dir().join(format!("{tag}-{}-{id}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("creating test directory: {e}"),
            }
        }
        unreachable!()
    }

    pub fn new(dir: std::path::PathBuf) -> Self {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;

    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[allow(dead_code)]
pub fn fixed_port() -> u16 {
    use std::net::{Ipv6Addr, SocketAddr, TcpStream};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU16, Ordering};
    use std::time::Duration;
    static NEXT: AtomicU16 = AtomicU16::new(0);
    static HELD: Mutex<Vec<std::fs::File>> = Mutex::new(Vec::new());
    let locks = std::env::temp_dir().join("rattle-anything-test-ports");
    std::fs::create_dir_all(&locks).unwrap();
    let base = 20_000 + (std::process::id() % 100) as u16 * 100;
    for _ in 0..10_000 {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let port = 20_000 + (base - 20_000 + n) % 10_000;
        let v4 = SocketAddr::from(([127, 0, 0, 1], port));
        let v6 = SocketAddr::from((Ipv6Addr::LOCALHOST, port));
        let answers = |addr: &SocketAddr| {
            TcpStream::connect_timeout(addr, Duration::from_millis(200)).is_ok()
        };
        if answers(&v4) || answers(&v6) {
            continue;
        }
        use rattle_anything::http::probe_bind;
        let free = probe_bind(v4).is_ok()
            && !matches!(probe_bind(v6), Err(e) if e.kind() == std::io::ErrorKind::AddrInUse);
        if !free {
            continue;
        }
        let Ok(lock) = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(locks.join(port.to_string()))
        else {
            continue;
        };
        if lock.try_lock().is_ok() {
            HELD.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(lock);
            return port;
        }
    }
    panic!("no free loopback port between 20000 and 29999");
}

pub fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rattle-anything"));
    for (key, _) in std::env::vars_os() {
        if key
            .to_str()
            .is_some_and(|k| k.starts_with("RATTLE_ANYTHING_") && k != "RATTLE_ANYTHING_REQUIRE")
        {
            cmd.env_remove(key);
        }
    }
    cmd
}

pub fn decide_obligations(repo: &std::path::Path) {
    use rattle_anything::obligations::standing::{attest, standing, waive};
    let before = standing(repo).unwrap();
    let mut ids: Vec<String> = before
        .blocking
        .uncovered
        .iter()
        .map(|u| u.id.clone())
        .collect();
    ids.extend(before.blocking.wildcards.iter().map(|w| w.id.clone()));
    ids.extend(before.blocking.fallbacks.iter().map(|f| f.id.clone()));
    if !ids.is_empty() {
        waive(repo, &ids, "fixture: its cases are the recorded examples").unwrap();
    }
    let families: Vec<_> = before.blocking.families.iter().map(|f| f.family).collect();
    if !families.is_empty() {
        attest(
            repo,
            &families,
            "fixture: nobody reads more than its detectors list",
        )
        .unwrap();
    }
    let after = standing(repo).unwrap();
    assert!(!after.blocks(), "{after:#?}");
}
