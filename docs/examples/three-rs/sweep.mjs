// node --expose-gc docs/examples/three-rs/sweep.mjs "$VERIFY_DIR" > sweep.json
// node docs/examples/three-rs/sweep.mjs --check "$VERIFY_DIR"   # validate without timing
// Use only a trusted tools/verify/run.sh directory. This builds Rust and executes JS and native code.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const check = process.argv[2] === '--check';
const args = process.argv.slice(check ? 3 : 2);
assert(args.length === 1 && args[0], 'pass one completed verify-* directory');
if (!check) assert.equal(typeof global.gc, 'function', 'run Node with --expose-gc');
const fixture = path.resolve(args[0]);
const driver = new URL('../../../src/batch_sweep.mjs', import.meta.url);
const { sweep } = await import(driver.href);
const sizes = [1, 2, 5, 10, 20, 50, 100, 200, 300, 600];
const minMs = 300;
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const read = name => fs.readFileSync(path.join(fixture, name));
const cases = read('bridge/cases.jsonl');
const lock = fs.readFileSync(new URL('batch.Cargo.lock', import.meta.url));
assert.equal(digest(cases), '61770fe1b1913f935c6c0e2606aa307093757bbe92762925d3190650cd24a713',
  'use the original 4,812-call recording described in README.md');
assert.equal(digest(lock), '3ce32cd83c5871272765851c16c68d3e91781b220cf276384ce68dac7b155cec',
  'expected the published batch.Cargo.lock');
const decode = (_, v) => v && Object.hasOwn(v, '$num') ? Number(v.$num) : v;
const recording = cases.toString().trim().split(/\r?\n/).map(line => JSON.parse(line, decode));
const curves = recording.filter(row => row.fn === 'sampleCurve');
const selected = curves.filter(({args: [t]}) => t >= 0 && t <= 1);
assert.equal(selected.length, 600);
const rows = selected.map(({args: [t, a, b, c, d]}) => [t, a, b, c, d]);
const expected = selected.map(row => row.ok);
const sampler = 'original/src/math/sample.js';
const { sampleCurve: original } = await import(pathToFileURL(path.join(fixture, sampler)).href);

// Same serial export as batch.mjs. The generated single-parameter batch cannot
// vary all five inputs together. The measured callback packs each chunk afresh.
const nativeBatch = String.raw`
#[napi(js_name = "sampleCurves")]
pub fn sample_curves(input: napi::bindgen_prelude::Float64Array) -> napi::Result<napi::bindgen_prelude::Float64Array> {
    crate::run(move || {
        let (rows, rest) = input.as_chunks::<5>();
        if !rest.is_empty() {
            return Err("expected five numbers per curve".into());
        }
        let mut out = Vec::with_capacity(rows.len());
        for &[t, x1, y1, x2, y2] in rows {
            out.push(port::sample_curve(t, x1, y1, x2, y2)?);
        }
        Ok(out.into())
    })
}
`;

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'three-rs-sweep-'));
try {
  const unit = path.join(scratch, 'bridge');
  const target = path.join(scratch, 'target');
  const inputs = ['bridge/build.rs', 'bridge/src/lib.rs', 'bridge/src/port.rs', 'bridge/src/wire.rs',
    'math-only/Cargo.toml', 'math-only/src/lib.rs', 'math-only/src/math/bezier.rs',
    'math-only/src/math/linear.rs', 'math-only/src/math/interpolant.rs', 'math-only/src/math/math_utils.rs'];
  for (const name of inputs) {
    const dest = path.join(scratch, name);
    fs.mkdirSync(path.dirname(dest), {recursive: true});
    fs.copyFileSync(path.join(fixture, name), dest);
  }
  fs.writeFileSync(path.join(unit, 'Cargo.toml'), read('base.toml') + '\n[dependencies.three-rs]\npath = "../math-only"\n');
  fs.writeFileSync(path.join(unit, 'Cargo.lock'), lock);
  fs.appendFileSync(path.join(unit, 'src/lib.rs'), nativeBatch);
  const env = {...process.env, CARGO_TARGET_DIR: target};
  delete env.CARGO_BUILD_BUILD_DIR;
  execFileSync('cargo', ['build', '--locked', '--release', '--lib', '--target-dir', target],
    {cwd: unit, env, stdio: ['ignore', 'ignore', 'inherit']});
  const library = {darwin: 'libmath_rs.dylib', linux: 'libmath_rs.so', win32: 'math_rs.dll'}[process.platform];
  assert(library, 'unsupported host');
  const addon = path.join(unit, 'math_rs.node');
  fs.copyFileSync(path.join(target, 'release', library), addon);
  const {sampleCurves} = createRequire(import.meta.url)(addon);
  function batch(rows, start, end) {
    const packed = new Float64Array((end - start) * 5);
    for (let i = start, j = 0; i < end; ++i) {
      const a = rows[i];
      packed[j++] = a[0]; packed[j++] = a[1]; packed[j++] = a[2]; packed[j++] = a[3]; packed[j++] = a[4];
    }
    return sampleCurves(packed);
  }

  for (const [i, row] of rows.entries()) assert.equal(original(...row), expected[i], `JS row ${i}`);
  for (const size of sizes) {
    for (let start = 0; start < rows.length; start += size) {
      const values = batch(rows, start, start + size);
      assert(values instanceof Float64Array && values.length === size);
      for (let i = 0; i < size; ++i) assert.equal(values[i], expected[start + i], `size ${size}, row ${start + i}`);
    }
  }
  // Collect once before the paired trials. No explicit collections inside a timed loop.
  if (!check) global.gc();
  const result = check ? null : await sweep({rows, expected, original, batch, sizes, minMs});
  console.log(JSON.stringify({
    benchmark: 'Three.js sampleCurve vs isolated three-rs math, serial custom N-API export. Fresh Float64Array packing and readback per chunk.',
    host: {platform: process.platform, os: os.release(), arch: process.arch, cpu: os.cpus()[0]?.model,
      node: process.version, napi: process.versions.napi, rustc: execFileSync('rustc', ['--version'], {encoding: 'utf8'}).trim()},
    sha256: {cases: digest(cases), lock: digest(lock), sampler_js: digest(read(sampler)), port_rs: digest(read('bridge/src/port.rs')),
      addon: digest(fs.readFileSync(addon)), script: digest(fs.readFileSync(new URL(import.meta.url))),
      driver: digest(fs.readFileSync(driver))},
    cases: {recording: recording.length, curves: curves.length, selected: rows.length,
      interior: rows.filter(([t]) => t > 0 && t < 1).length,
      negative_zero_times: rows.filter(([t]) => Object.is(t, -0)).length,
      nonfinite_parameters: rows.filter(row => !row.every(Number.isFinite)).length,
      selection: '0 <= t <= 1 in recorded order, including duplicates and endpoints'},
    validation: 'Each JS and batch result matched its recording under Object.is, including signed zeros and NaN.',
    sizes, minMs, check_only: check, result,
  }, null, 2));
} finally {
  fs.rmSync(scratch, {recursive: true, force: true});
}
