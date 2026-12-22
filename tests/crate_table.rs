mod common;

use std::path::Path;

use serde_json::Value;

const JUDGEMENT: &str = "Fit is a judgement; no row here was tested.";

fn project(tag: &str, source: &str) -> common::Scratch {
    let dir = common::Scratch::unique(tag);
    std::fs::write(
        dir.join("package.json"),
        "{\"name\":\"x\",\"type\":\"module\",\"dependencies\":{\"ignore\":\"5.3.2\"}}\n",
    )
    .unwrap();
    std::fs::write(dir.join("price.ts"), source).unwrap();
    dir
}

fn run(args: &[&str], dir: &Path) -> String {
    let out = common::cli().args(args).arg(dir).output().unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

const USES_IGNORE: &str = "import ignore from 'ignore'\n\
     export const hidden = (rule: string, path: string): boolean => ignore().add(rule).ignores(path)\n";

#[test]
fn each_crate_table_says_once_that_fit_is_a_judgement() {
    let dir = project("crate-table", USES_IGNORE);
    let plan = run(&["analyze"], &dir);
    assert_eq!(plan.matches(JUDGEMENT).count(), 1, "{plan}");
    let table = plan.split_once("npm dependencies\n").unwrap().1;
    let row = table.find("| `ignore` |").unwrap();
    assert!(row < table.find(JUDGEMENT).unwrap(), "{plan}");
    assert!(table[row..].contains("`Foo.TXT`"), "{plan}");

    let whole = run(&["analyze", "--whole-app"], &dir);
    assert_eq!(whole.matches(JUDGEMENT).count(), 2, "{whole}");

    let json: Value = serde_json::from_str(&run(&["analyze", "--json"], &dir)).unwrap();
    let row = &json["dependencies"][0];
    assert_eq!(row["fit"], "good", "{row}");
    assert_eq!(row["crates"], "ignore", "{row}");
}

#[test]
fn a_plan_without_dependencies_has_no_line_about_fit() {
    let dir = project(
        "crate-table-none",
        "export const twice = (x: number): number => x * 2\n",
    );
    let plan = run(&["analyze"], &dir);
    assert!(!plan.contains(JUDGEMENT), "{plan}");
}

#[test]
fn the_plan_says_how_to_get_the_js_helpers_and_following_it_works() {
    let dir = project(
        "js-helpers",
        "export const price = (x: number): string => `${Math.round(x)} USD`\n",
    );
    let plan = run(&["analyze"], &dir);
    assert!(plan.contains("`js::number_to_string`"), "{plan}");
    let advice = plan
        .lines()
        .find(|l| l.contains("`src/js.rs`"))
        .unwrap_or_else(|| panic!("no word about src/js.rs in {plan}"));
    assert!(
        advice.contains("create it empty") && advice.contains("rattle-anything refresh"),
        "{advice}"
    );

    let unit = dir.join("price-rs");
    let out = common::cli()
        .arg("bridge")
        .arg(&*dir)
        .args(["price.ts", "--kind", "napi", "--out"])
        .arg(&unit)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let helpers = unit.join("src/js.rs");
    assert!(!helpers.exists());
    std::fs::write(&helpers, "").unwrap();
    run(&["refresh"], &unit);
    let helpers = std::fs::read_to_string(helpers).unwrap();
    for name in ["number_to_string", "math_round", "sort"] {
        assert!(helpers.contains(&format!("pub fn {name}")), "{name}");
    }
    let lib = std::fs::read_to_string(unit.join("src/lib.rs")).unwrap();
    assert!(lib.contains("mod js;"), "{lib}");
}

#[test]
fn a_plan_that_names_no_js_helper_does_not_explain_the_module() {
    let dir = project(
        "js-helpers-none",
        "export const shout = (s: string): string => s + '!'\n",
    );
    let plan = run(&["analyze"], &dir);
    assert!(!plan.contains("src/js.rs"), "{plan}");
}
