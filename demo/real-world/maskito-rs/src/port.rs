//! The Rust port of `projects/rust-adapter/src/maskito.ts`: Maskito's `maskitoTransform` and the
//! kit's date, date range, date-time, number, time and pattern masks, with their parse and
//! stringify helpers, as the adapter calls them.
//! Maskito (https://github.com/taiga-family/maskito) is under the Apache License 2.0; see its
//! LICENSE.

#![deny(unsafe_code)]

use serde_json::{Value, json};

mod adapter;
mod core;
mod err;
mod jdate;
mod jnum;
#[allow(dead_code, clippy::enum_variant_names)]
mod jsre;
mod jstr;
mod jsv;
mod kdate;
mod knum;
mod kproc;
mod ktime;
mod kutil;
mod rx;
mod tz;
#[rustfmt::skip]
mod tzdata;

use jsv::V;

#[napi_derive::module_init]
fn take_the_zone_at_load() {
    tz::at_load();
}

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn date_json(t: f64) -> Value {
    json!({ "$date": jdate::to_iso_string(t).unwrap_or_else(|| "Invalid".into()) })
}

pub fn transform(spec: Value, value: String) -> Result<Vec<u16>, String> {
    Ok(adapter::transform(&V::from_json(&spec), &units(&value))?)
}

pub struct TransformIndex {
    items: Vec<Vec<u16>>,
}

impl TransformIndex {
    pub fn new(items: Vec<String>) -> Self {
        Self {
            items: items.iter().map(|s| units(s)).collect(),
        }
    }

    pub fn run(&self, spec: Value) -> Result<Vec<Vec<u16>>, String> {
        use rayon::prelude::*;
        let spec = V::from_json(&spec);
        self.items
            .par_iter()
            .map(|item| adapter::transform(&spec, item).map_err(String::from))
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    }
}

pub fn transform_state(spec: Value, value: String, from: f64, to: f64) -> Result<Value, String> {
    let state = adapter::transform_state(&V::from_json(&spec), &units(&value), from, to)?;
    Ok(json!({
        "value": crate::js::utf16_string(&state.value),
        "selection": [state.selection.0, state.selection.1],
    }))
}

pub fn transform_each(spec: Value, values: Vec<String>) -> Result<Value, String> {
    let out = adapter::transform_each(&V::from_json(&spec), values.iter().map(String::as_str))?;
    Ok(Value::Array(
        out.iter().map(|s| crate::js::utf16_string(s)).collect(),
    ))
}

pub fn parse_number(value: String, params: Value) -> Result<f64, String> {
    Ok(
        match adapter::parse_number(&units(&value), &V::from_json(&params), false)? {
            Some(jnum::Numeric::Num(n)) => n,
            _ => f64::NAN,
        },
    )
}

pub fn parse_number_bigint(value: String, params: Value) -> Result<Option<Value>, String> {
    Ok(
        match adapter::parse_number(&units(&value), &V::from_json(&params), true)? {
            Some(jnum::Numeric::Big(b)) => Some(json!({ "$bigint": b.to_string() })),
            Some(jnum::Numeric::Num(n)) => Some(crate::js::number(n)),
            None => None,
        },
    )
}

pub fn stringify_number(value: Value, params: Value) -> Result<Vec<u16>, String> {
    Ok(adapter::stringify_number(
        &V::from_json(&value),
        &V::from_json(&params),
    )?)
}

pub fn parse_date(value: String, params: Value) -> Result<Option<Value>, String> {
    Ok(adapter::parse_date(&units(&value), &V::from_json(&params))?.map(date_json))
}

pub fn stringify_date(date: Value, params: Value) -> Result<Vec<u16>, String> {
    Ok(adapter::stringify_date(
        &V::from_json(&date),
        &V::from_json(&params),
    )?)
}

pub fn parse_time(value: String, params: Value) -> Result<f64, String> {
    Ok(adapter::parse_time(&units(&value), &V::from_json(&params))?)
}

pub fn stringify_time(milliseconds: f64, params: Value) -> Result<Vec<u16>, String> {
    Ok(adapter::stringify_time(
        milliseconds,
        &V::from_json(&params),
    )?)
}

pub fn parse_date_time(value: String, params: Value) -> Result<Option<Value>, String> {
    Ok(adapter::parse_date_time(&units(&value), &V::from_json(&params))?.map(date_json))
}

pub fn stringify_date_time(date: Value, params: Value) -> Result<Vec<u16>, String> {
    Ok(adapter::stringify_date_time(
        &V::from_json(&date),
        &V::from_json(&params),
    )?)
}
