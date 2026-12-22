// Loads the wasm-bindgen (nodejs target) output built by `rattle-anything build`.
const native = require('./pkg/plugins_rs.js')
module.exports = native
