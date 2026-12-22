//! The format in which values cross to a port that Rattle compiled, as rustc compiles it.

#![allow(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use wire::{Reader, Wire};

#[path = "../src/rattle/wire.rs.in"]
mod wire;

mod wire_json {
    use super::wire::{Reader, Wire};
    include!("../src/rattle/wire_json.rs.in");
}

#[test]
fn a_reply_says_its_length_and_can_be_freed() {
    let mut out = wire::reply();
    "ok".to_string().put(&mut out);
    let length = out.len();
    let reply = wire::finish(out);
    // SAFETY: a reply starts with its length.
    assert_eq!(
        unsafe { *reply.cast::<[u8; 8]>() },
        (length as u64).to_le_bytes()
    );
    wire::free(reply);
}

#[test]
fn values_come_back_from_the_wire_as_they_went_in() {
    fn check<T: Wire + PartialEq + std::fmt::Debug>(value: T) {
        let mut bytes = Vec::new();
        value.put(&mut bytes);
        let mut from = Reader::new(&bytes);
        assert_eq!(T::get(&mut from), value);
        // Nothing is left over: the next value starts where this one ends.
        bytes.push(7);
        let mut from = Reader::new(&bytes);
        let _ = T::get(&mut from);
        assert_eq!(u8::get(&mut from), 7);
    }
    check((i64::MIN, u64::MAX, -0.5f32, f64::INFINITY));
    check((true, 'é', ()));
    check("a😀".to_string());
    check(vec![Some(String::new()), None]);
    check(Ok::<Vec<u8>, String>(vec![0, 255]));
    check(Err::<Box<i8>, String>("no".into()));
    check(BTreeMap::from([(1u16, vec![1usize]), (2, vec![])]));
    check(HashSet::from([3i32, -3]));
    check(serde_json::json!({
        "z": [null, true, -1, u64::MAX, 1.5, "x"],
        "a": { "nested": {} },
    }));
    let mut bytes = Vec::new();
    f64::NAN.put(&mut bytes);
    assert!(f64::get(&mut Reader::new(&bytes)).is_nan());
}
