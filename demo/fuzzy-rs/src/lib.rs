use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

fn fuzzy_score_inner(query: String, text: String) -> Result<f64, String> {
    let out = port::fuzzy_score(query, text);
    Ok(out)
}

#[wasm_bindgen(js_name = "fuzzyScore")]
pub fn fuzzy_score(query: String, text: String) -> Result<f64, JsError> {
    fuzzy_score_inner(query, text).map_err(|e| JsError::new(&e))
}
