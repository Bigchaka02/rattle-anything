// Compiled with the `serde_json` crate by `tests/rattle_wire.rs`, and with the stand-in by a unit test
// in `src/rattle.rs`: what a port does with JSON gives the same answers in both.
#[test]
fn json_idioms_work() {
    use serde_json::{Map, Value, json};

    let mut value = json!({ "name": "x", "n": 2, "f": 1.5, "on": true, "list": [1, "b", null] });
    let name = String::from("name");
    assert!(value["name"] == "x" && value["name"] == *"x" && "x" == value["name"]);
    let x = String::from("x");
    assert!(value[&*name] == x && value.get(&name).is_some());
    assert!(value["n"] == 2 && value["n"] == 2u64 && value["f"] == 1.5 && value["on"] == true);
    assert!(value["n"].is_i64() && value["n"].is_u64() && value["f"].is_f64());
    assert!(!value["n"].is_f64() && value["n"] != 2.5 && value["name"] != 2);
    assert_eq!(value["n"].as_number().unwrap().to_string(), "2");
    assert_eq!(value["list"].get(1).and_then(Value::as_str), Some("b"));
    assert_eq!((value["list"].get(9), value.get(0)), (None, None));
    value["list"][0] = json!(7);
    *value.get_mut("n").unwrap() = Value::from(3);
    assert_eq!(value["list"].take(), json!([7, "b", null]));
    assert!(value["list"].is_null() && Value::default().is_null());
    assert_eq!((1..3).collect::<Value>(), json!([1, 2]));
    assert_eq!(Value::from(0.5f32), json!(0.5));

    let mut map = Map::new();
    for at in 0..40 {
        map.entry(format!("k{at}")).or_insert_with(|| json!(at));
    }
    *map.entry("k1").or_insert(Value::Null) = json!("one");
    map.retain(|key, value| key == "k1" || value.as_i64().is_some_and(|it| it % 13 == 0));
    for value in map.values_mut() {
        if value.is_i64() {
            *value = json!(value.as_i64().unwrap() + 1);
        }
    }
    for (key, value) in map.iter_mut() {
        if key == "k39" {
            *value = Value::Null;
        }
    }
    map.extend([("z".to_string(), json!([]))]);
    assert_eq!(map["k1"], "one");
    let text = Value::Object(map.clone()).to_string();
    assert_eq!(text, r#"{"k0":1,"k1":"one","k13":14,"k26":27,"k39":null,"z":[]}"#);
    map.clear();
    assert!(map.is_empty() && map.get("k1").is_none());
}
