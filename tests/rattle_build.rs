//! `build` with a Rattle compiler: what it stages, the calls it writes and the join.
//!
//! `fixtures/rattle-by-rustc.sh` takes the compiler's place, since the real one takes hours to
//! build. So this covers everything but what Rattle accepts of the generated code.
//!
//! With `RATTLE_TEST_HOME` set to the `rattle/` folder of a checkout whose compiler is built, the
//! same tests run with that compiler.

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

mod common;

use std::path::Path;
use std::process::Command;

fn write(path: impl AsRef<Path>, text: &str) {
    std::fs::create_dir_all(path.as_ref().parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A command that builds with a checkout that has an empty library, or with the real one.
fn command(root: &Path, args: &[&str]) -> Command {
    if let Some(home) = std::env::var_os("RATTLE_TEST_HOME") {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rattle-anything"));
        cmd.args(args).current_dir(root).env("RATTLE_HOME", home);
        cmd.env_remove("RATTLE").env_remove("RATTLE_OPT");
        return cmd;
    }
    let home = root.join("rattle");
    for name in ["core", "os", "access", "global", "alloc", "heap", "std"] {
        write(home.join("library").join(name).join("src/lib.rt"), "");
        write(
            home.join("library").join(name).join("BUILD.bazel"),
            "deps = []",
        );
    }
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rattle-anything"));
    cmd.args(args)
        .current_dir(root)
        .env("RATTLE_HOME", home)
        .env(
            "RATTLE",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/rattle-by-rustc.sh"
            ),
        )
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env_remove("RATTLE_OPT");
    cmd
}

fn run(cmd: &mut Command) -> String {
    let output = cmd.output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    text
}

#[test]
fn values_and_classes_cross_to_code_that_was_joined() {
    if !common::have("node") {
        return;
    }
    let scratch = common::Scratch::unique("rattle-anything-join-build");
    let root = scratch.0.clone();
    write(
        root.join("src/box.ts"),
        "export class Counter {\n  private n = 0\n  constructor(start: number, private name: string) { this.n = start }\n  \
         add(by: number): number { this.n += by; return this.n }\n  label(): string { return this.name + this.n }\n}\n\
         export function tail(text: string, from: number): string { return text.slice(from) }\n\
         export function fill(items: number[], value: number): number[] { items.fill(value); return items }\n\
         export function move(args: number[], result: number): number { return args.reduce((a, b) => a + b, result) }\n\
         export function matches(what: RegExp, text: string): boolean { return what.test(text) }\n\
         export function count(words: string[]): Record<string, number> { const o: Record<string, number> = {}; \
         for (const w of words) o[w] = (o[w] ?? 0) + 1; return o }\n",
    );
    // Rattle has no wasm target, so this is a napi crate without being asked for.
    run(&mut command(&root, &["bridge", ".", "src/box.ts"]));
    let port = root.join("rust/box-rs/src/port.rt");
    assert!(
        std::fs::read_to_string(&port)
            .unwrap()
            .contains("pub struct Counter")
    );
    write(&port, include_str!("fixtures/box-port.rt"));
    run(&mut command(&root, &["build", "rust/box-rs"]));

    let engine = std::fs::read_to_string(root.join("rust/box-rs/.rattle-anything/engine.json"));
    assert!(engine.unwrap().contains("\"rattle\""));
    write(
        root.join("use.cjs"),
        "const m = require('./rust/box-rs/index.cjs')\n\
         const xs = [1, 2], c = new m.Counter(2.5, 'n')\n\
         let error; try { new m.Counter(-1, 'x') } catch (e) { error = e.message }\n\
         console.log(JSON.stringify([m.tail('a😀b', 1), m.fill(xs, 7), xs, m.count(['x', 'y', 'x']), m.move([1, 2], 3), m.matches(/b/i, 'aB'), c.add(0.5), c.label(), error]))\n",
    );
    assert_eq!(
        run(Command::new("node").arg("use.cjs").current_dir(&root)).trim(),
        r#"["😀b",[7,7],[7,7],{"x":2,"y":1},6,true,3,"n3","negative"]"#
    );

    // The port panics on an empty text, which ends the process that `diff` runs it in.
    write(
        root.join("calls.jsonl"),
        "{\"fn\":\"tail\",\"args\":[\"ab\",1]}\n{\"fn\":\"matches\",\"args\":[{\"$regexp\":{\"source\":\"b\",\"flags\":\"i\"}},\"\"]}\n",
    );
    let inputs = ["--count", "0", "--inputs", "calls.jsonl"];
    run(command(&root, &["record", "rust/box-rs"]).args(inputs));
    let error = fails(&mut command(&root, &["diff", "rust/box-rs"]));
    assert!(error.contains("(`matches`): the port panicked"), "{error}");

    // Bindings that only know the Rust copy would run it, and the crate would still say Rattle.
    let lib = root.join("rust/box-rs/src/lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    write(
        &lib,
        &text.replace("#[cfg(not(rattle))]\n", "").replacen(
            "#[cfg(rattle)]\npub mod port",
            "#[cfg(rattle)]\npub mod unused",
            1,
        ),
    );
    let error = fails(&mut command(&root, &["build", "rust/box-rs"]));
    assert!(error.contains("rattle-anything refresh"), "{error}");
    write(&lib, &text);

    // A function that takes a borrowed iterator can't be called through bytes.
    let source = std::fs::read_to_string(&port).unwrap();
    write(
        &port,
        &source.replace("(args: Vec<f64>,", "(args: impl Iterator<Item = f64>,"),
    );
    let error = fails(&mut command(&root, &["build", "rust/box-rs"]));
    assert!(
        error.contains("Rattle can't be called for `r#move`"),
        "{error}"
    );
}

fn fails(cmd: &mut Command) -> String {
    let output = cmd.output().unwrap();
    assert!(!output.status.success());
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_port_that_does_not_compile_says_where() {
    let scratch = common::Scratch::unique("rattle-anything-join-refused");
    let root = scratch.0.clone();
    write(
        root.join("src/one.ts"),
        "export function one(): number { return 1 }\n",
    );
    run(&mut command(
        &root,
        &["bridge", ".", "src/one.ts", "--kind", "napi"],
    ));
    let refuse = root.join("refuse.sh");
    std::fs::copy("/bin/false", &refuse).unwrap();
    let output = command(&root, &["build", "rust/one-rs"])
        .env("RATTLE", &refuse)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !output.status.success() && text.contains("rattle interface failed"),
        "{text}"
    );
}

/// Rattle's first stage takes hours less than the finished compiler, and is enough to build a port.
#[test]
fn the_first_stage_builds_without_being_asked() {
    if !common::have("node") || std::env::var_os("RATTLE_TEST_HOME").is_some() {
        return;
    }
    let scratch = common::Scratch::unique("rattle-anything-join-stage1");
    let root = scratch.0.clone();
    write(
        root.join("src/one.ts"),
        "export function one(): number { return 1 }\n",
    );
    run(&mut command(&root, &["bridge", ".", "src/one.ts"]));
    write(
        root.join("rust/one-rs/src/port.rt"),
        "#![dialect(Rust)]\n\npub fn one() -> Result<f64, String> {\n    Ok(1.0)\n}\n",
    );
    let first = root.join("rattle/build/stage1/bootstrap");
    std::fs::create_dir_all(first.parent().unwrap()).unwrap();
    let stand_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rattle-by-rustc.sh");
    std::os::unix::fs::symlink(stand_in, &first).unwrap();
    let build = || {
        let mut cmd = command(&root, &["build", "rust/one-rs"]);
        cmd.env_remove("RATTLE");
        cmd
    };
    run(&mut build());
    let engine = root.join("rust/one-rs/.rattle-anything/engine.json");
    let engine = std::fs::read_to_string(engine).unwrap();
    assert!(engine.contains("\"baseline\""), "{engine}");
    let one = "console.log(require('./rust/one-rs/index.cjs').one())";
    let node = run(Command::new("node").args(["-e", one]).current_dir(&root));
    assert_eq!(node.trim(), "1");

    let error = fails(build().env("RATTLE_OPT", "O3"));
    assert!(error.contains("has no optimizer"), "{error}");
}
