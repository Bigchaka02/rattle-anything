//! `build` with a Rattle compiler: what it stages, the calls it writes and the join.
//!
//! `fixtures/rattle-by-rustc.sh` takes the compiler's place, since the real one takes hours to
//! build. So this covers everything but what Rattle accepts of the generated code.

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

mod common;

use std::path::Path;
use std::process::Command;

fn write(path: impl AsRef<Path>, text: &str) {
    std::fs::create_dir_all(path.as_ref().parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A checkout with an empty library, and the commands that build with it.
fn command(root: &Path, args: &[&str]) -> Command {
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
         export function count(words: string[]): Record<string, number> { const o: Record<string, number> = {}; \
         for (const w of words) o[w] = (o[w] ?? 0) + 1; return o }\n",
    );
    run(&mut command(
        &root,
        &["bridge", ".", "src/box.ts", "--kind", "napi"],
    ));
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
         console.log(JSON.stringify([m.tail('a😀b', 1), m.fill(xs, 7), xs, m.count(['x', 'y', 'x']), c.add(0.5), c.label(), error]))\n",
    );
    assert_eq!(
        run(Command::new("node").arg("use.cjs").current_dir(&root)).trim(),
        r#"["😀b",[7,7],[7,7],{"x":2,"y":1},3,"n3","negative"]"#
    );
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
