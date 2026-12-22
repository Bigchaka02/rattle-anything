mod common;

use std::process::Command;

use rattle_anything::{
    bridge,
    harness::{self, DiffOptions},
    process,
};

const SOURCE: &str = r#"package maps

import "sort"

type UserID string

type Entry struct {
	Meta  map[string]int `json:"meta"`
	Extra map[string]int `json:"extra,omitempty"`
	Weird map[string]int `json:"🔥"`
}

func Plain(values map[string]int) map[string]int { return values }

func Defined(values map[UserID]int) map[UserID]int { return values }

func PlainNested(values map[string]map[string]int) map[string]map[string]int { return values }

func Nested(values map[UserID]map[string]int) map[UserID]map[string]int { return values }

func Entries(values map[UserID]Entry) map[UserID]Entry { return values }

func Nil() map[string]int { return nil }

func NilNested() map[string]map[string]int { return map[string]map[string]int{"x": nil} }

func Empty() map[string]int { return map[string]int{} }

func SortWithNilMap(values []string, labels map[string]string) { sort.Strings(values) }
"#;

const PORT: &str = r#"#![forbid(unsafe_code)]

use std::collections::HashMap;

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Entry {
    pub meta: HashMap<String, i64>,
    #[serde(default)]
    pub extra: HashMap<String, i64>,
    #[serde(rename = "Weird")]
    pub weird: HashMap<String, i64>,
}

pub fn plain(values: HashMap<String, i64>) -> Result<HashMap<String, i64>, String> {
    Ok(values)
}

pub fn defined(values: HashMap<String, i64>) -> Result<HashMap<String, i64>, String> {
    Ok(values)
}

pub fn plain_nested(
    values: HashMap<String, HashMap<String, i64>>,
) -> Result<HashMap<String, HashMap<String, i64>>, String> {
    Ok(values)
}

pub fn nested(
    values: HashMap<String, HashMap<String, i64>>,
) -> Result<HashMap<String, HashMap<String, i64>>, String> {
    Ok(values)
}

pub fn entries(
    values: HashMap<String, Entry>,
) -> Result<HashMap<String, Entry>, String> {
    Ok(values)
}

pub fn nil() -> Result<HashMap<String, i64>, String> {
    Ok(HashMap::new())
}

pub fn nil_nested() -> Result<HashMap<String, HashMap<String, i64>>, String> {
    Ok(HashMap::from([("x".into(), HashMap::new())]))
}

pub fn empty() -> Result<HashMap<String, i64>, String> {
    Ok(HashMap::new())
}

pub fn sort_with_nil_map(
    values: &mut Vec<String>,
    _labels: HashMap<String, String>,
) -> Result<(), String> {
    values.sort();
    Ok(())
}
"#;

const GO_TEST: &str = r#"package maps

import (
	"reflect"
	"testing"
)

func TestNilAndEmptyMaps(t *testing.T) {
	plainSlice := []string{"unchanged"}
	if got := rattleAnythingEncode(plainSlice); reflect.ValueOf(got).Pointer() != reflect.ValueOf(plainSlice).Pointer() {
		t.Fatalf("rattleAnythingEncode copied a plain []string")
	}
	nestedArray := rattleAnythingEncode([][1]map[string]int{{nil}}).([]any)[0].([]any)
	if values := nestedArray[0].(map[string]any); values == nil || len(values) != 0 {
		t.Fatalf("nested array nil map = %#v, want a non-nil empty map", values)
	}
	encodedEntry := rattleAnythingEncode(Entry{}).(map[string]any)
	if _, wrong := encodedEntry["🔥"]; wrong {
		t.Fatalf("invalid JSON tag was used as a field name: %#v", encodedEntry)
	}
	if values, ok := encodedEntry["Weird"].(map[string]any); !ok || values == nil || len(values) != 0 {
		t.Fatalf("invalid JSON tag fallback = %#v, want Weird:{}", encodedEntry)
	}
	plainNil := Plain(nil)
	plainEmpty := Plain(map[string]int{})
	definedNil := Defined(nil)
	definedEmpty := Defined(map[UserID]int{})
	for name, values := range map[string]any{
		"Plain(nil)":    plainNil,
		"Plain(empty)":  plainEmpty,
		"Defined(nil)":  definedNil,
		"Defined(empty)": definedEmpty,
	} {
		switch values := values.(type) {
		case map[string]int:
			if values == nil || len(values) != 0 {
				t.Fatalf("%s = %#v, want a non-nil empty map", name, values)
			}
		case map[UserID]int:
			if values == nil || len(values) != 0 {
				t.Fatalf("%s = %#v, want a non-nil empty map", name, values)
			}
		}
	}
	for name, values := range map[string]map[string]int{
		"PlainNested": PlainNested(map[string]map[string]int{"x": nil})["x"],
		"Nested":      Nested(map[UserID]map[string]int{"x": nil})["x"],
	} {
		if values == nil || len(values) != 0 {
			t.Fatalf("%s nested nil map = %#v, want a non-nil empty map", name, values)
		}
	}
	entries := Entries(map[UserID]Entry{"x": {}})
	if values := entries["x"].Meta; values == nil || len(values) != 0 {
		t.Fatalf("Entries nested struct nil map = %#v, want a non-nil empty map", values)
	}
	if values := entries["x"].Extra; values == nil || len(values) != 0 {
		t.Fatalf("Entries omitempty nil map = %#v, want a non-nil empty map", values)
	}
}
"#;

#[test]
fn nil_and_empty_string_key_maps_cross_the_go_bridge_as_empty_maps() {
    if !common::have("go") {
        return;
    }
    let root = common::Scratch::unique("rattle-anything-go-maps");
    std::fs::write(root.join("go.mod"), "module example.com/maps\n\ngo 1.21\n").unwrap();
    std::fs::write(root.join("maps.go"), SOURCE).unwrap();
    let out = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "maps.go",
        kind: None,
        out: Some(out.clone()),
        name: Some("maps-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    rattle_anything::rattle::write_port(out.join("src/port.rs"), PORT).unwrap();
    bridge::refresh(&out).unwrap();
    let inputs = root.join("map-results.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\":\"Nil\",\"args\":[]}\n{\"fn\":\"NilNested\",\"args\":[]}\n{\"fn\":\"Empty\",\"args\":[]}\n{\"fn\":\"SortWithNilMap\",\"args\":[[\"b\",\"a\"],null]}\n",
    )
    .unwrap();
    harness::record(&harness::RecordOptions {
        crate_dir: &out,
        count: 0,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let recorded: Vec<serde_json::Value> = std::fs::read_to_string(out.join("cases.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let result = |name: &str| &recorded.iter().find(|case| case["fn"] == name).unwrap()["ok"];
    assert_eq!(result("Nil"), &serde_json::Value::Null, "{recorded:?}");
    assert_eq!(
        result("NilNested"),
        &serde_json::json!({"x": null}),
        "{recorded:?}"
    );
    assert_eq!(result("Empty"), &serde_json::json!({}), "{recorded:?}");
    let sorted = recorded
        .iter()
        .find(|case| case["fn"] == "SortWithNilMap")
        .unwrap();
    assert_eq!(
        sorted["args_after"],
        serde_json::json!([["a", "b"], null]),
        "{recorded:?}"
    );
    harness::build(&out).unwrap();
    let diff = harness::diff(&DiffOptions {
        crate_dir: &out,
        module: None,
        ignore_key_order: false,
        node_args: &[],
        float_tolerance: None,
    })
    .unwrap();
    assert_eq!((diff.failed, diff.passed), (0, 4), "{diff:#?}");
    std::fs::write(out.join("go/maps_test.go"), GO_TEST).unwrap();
    let result = process::output(
        Command::new("go")
            .args(["test", "-v", "."])
            .current_dir(out.join("go"))
            .env("GOTOOLCHAIN", "local")
            .env("GOWORK", "off")
            .env("CGO_ENABLED", "1"),
        process::TESTS,
    )
    .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
