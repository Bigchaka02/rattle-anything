// Usage: node --expose-gc batch.mjs /path/to/target/verify-XXXXXXXX > timing.json
// Needs a completed tools/verify/run.sh run from the three-rs fork.
// Build only in a fresh temporary directory. No changes to the source fixture.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import {createRequire} from 'node:module';
import os from 'node:os';
import path from 'node:path';
import {setImmediate as yieldTurn} from 'node:timers/promises';
import {pathToFileURL} from 'node:url';

assert.equal(process.argv.length, 3, 'pass the verify-* directory');
assert.equal(typeof global.gc, 'function', 'run Node with --expose-gc');
const fixture = path.resolve(process.argv[2]);
const read = (name) => fs.readFileSync(path.join(fixture, name), 'utf8');
const digest = (s) => createHash('sha256').update(s).digest('hex');
const cases = read('bridge/cases.jsonl');
const decode = (_k,v) => v !== null && typeof v === 'object' && Object.hasOwn(v, '$num') ? Number(v.$num) : v;
const recording = cases.trim().split(/\r?\n/).map(line => JSON.parse(line, decode));
const curves = recording.filter(r => r.fn === 'sampleCurve');
const selected = curves.filter(r => r.args[0] >= 0 && r.args[0] <= 1);
assert(selected.length > 0);
assert(selected.every(r => r.args.length === 5 && r.args.every(x => typeof x === 'number') && typeof r.ok === 'number'));
// Reset the JS storage layout after marker decoding. These ordinary arrays
// are the shared starting point of all four end-to-end paths.
const rows = selected.map(({args:a}) => [a[0],a[1],a[2],a[3],a[4]]);
const expected = selected.map(r => r.ok);
const n = rows.length;
const {sampleCurve} = await import(pathToFileURL(path.join(fixture, 'original/src/math/sample.js')).href);
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'curve-bench-'));
const unit = path.join(scratch,'bridge');
const target = path.join(scratch, 'target');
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

function build() {
  fs.mkdirSync(unit);
  for (const file of ['math-only', 'bridge/build.rs', 'bridge/src']) {
    fs.cpSync(path.join(fixture,file),path.join(scratch,file),{recursive:true});
  }
  const cargo = read('base.toml') + '\n[dependencies.three-rs]\npath = "../math-only"\n';
  fs.writeFileSync(path.join(unit,'Cargo.toml'),cargo);
  fs.appendFileSync(path.join(unit,'src/lib.rs'),nativeBatch);
  // The generated scalar bridge has a secondary route for argument shapes
  // other than five JS numbers. Make that route an explicit fatal error.
  const wire = read('bridge/index.cjs');
  const guarded = wire.replace('const json = module.exports.sampleCurve\n',
    'const json = () => { throw new Error("unexpected alternate path") }\n');
  assert.notEqual(guarded, wire);
  fs.writeFileSync(path.join(unit,'index.cjs'),guarded);
  const env = {...process.env, CARGO_TARGET_DIR:target};
  delete env.CARGO_BUILD_BUILD_DIR;
  const lock = path.join(path.dirname(process.argv[1]), 'batch.Cargo.lock');
  if (fs.existsSync(lock)) fs.copyFileSync(lock, path.join(unit,'Cargo.lock'));
  else execFileSync('cargo', ['generate-lockfile'], {cwd:unit,env,stdio:['ignore','ignore','inherit']});
  execFileSync('cargo', ['build','--locked','--lib','--release','--target-dir',target], {cwd:unit,env,stdio:['ignore','ignore','inherit']});
  const filename = {darwin:'libmath_rs.dylib',linux:'libmath_rs.so',win32:'math_rs.dll'}[process.platform];
  assert(filename,'unsupported host');
  const addon = path.join(unit, 'math_rs.node');
  fs.copyFileSync(path.join(target,'release',filename),addon);
  const require = createRequire(import.meta.url);
  const native = require(addon);
  // Keep the raw scalar before index.cjs decorates the module exports.
  const direct = native.sampleCurve;
  const batch = native.sampleCurves;
  const generated = require(path.join(unit,'index.cjs')).sampleCurve;
  assert.notEqual(direct, generated);
  for (const fn of [direct, generated, batch]) assert.equal(typeof fn, 'function');
  return {direct, generated, batch};
}

function scalarLoop(fn) {
  return function () {
    const out = new Float64Array(n);
    for (let i=0; i<n; ++i) {
      const a=rows[i];
      out[i] = fn(a[0],a[1],a[2],a[3],a[4]);
    }
    return out;
  };
}

function packedLoop(batch) {
  return function () {
    // Allocate and fill every input buffer inside the timed operation.
    const input = new Float64Array(5*n);
    for (let i=0, j=0; i<n; ++i) {
      const a=rows[i];
      input[j++]=a[0]; input[j++]=a[1]; input[j++]=a[2]; input[j++]=a[3]; input[j++]=a[4];
    }
    return batch(input);
  };
}

function check(fn, name) {
  const values=fn();
  assert(values instanceof Float64Array);
  assert.equal(values.length,n);
  for (let i=0; i<n; ++i) {
    assert(Object.is(expected[i],values[i]), name + ' differs at selected row ' + i);
  }
}

function consume(values) {
  // Read all outputs, including NaNs, without one NaN poisoning the checksum.
  let sum=0;
  for (let i=0; i<n; ++i) sum += Number.isFinite(values[i]) ? values[i] : 0;
  return sum;
}

const clock = process.hrtime.bigint;
const warmups=1500;
const repetitions=4000;
const runs=5;
const rowChecksum = consume(expected);
function measure(fn, count) {
  let sum=0;
  const t0=clock();
  for (let i=0; i<count; ++i) sum += consume(fn());
  const elapsed=Number(clock()-t0);
  let reference=0;
  for (let i=0; i<count; ++i) reference += rowChecksum;
  assert(Object.is(sum,reference) && Number.isFinite(sum),'invalid aggregate checksum');
  return elapsed/(count*n);
}

try {
  const {direct, generated, batch} = build();
  const jobs={
    three_js:scalarLoop(sampleCurve),
    generated_scalar:scalarLoop(generated),
    raw_scalar:scalarLoop(direct),
    packed_batch:packedLoop(batch),
  };
  const names=Object.keys(jobs);
  for (const name of names) check(jobs[name],name);
  for (const name of names) { measure(jobs[name],warmups); await yieldTurn(); }
  const samples=Object.fromEntries(names.map(name=>[name,[]]));
  const order=[];
  for (let r=0;r<runs;++r) {
    const rotation=r % names.length;
    const sequence=r===4 ? [...names].reverse() : names.slice(rotation).concat(names.slice(0,rotation));
    order.push(sequence);
    for (const name of sequence) {
      await yieldTurn(); global.gc(); await yieldTurn();
      samples[name].push(measure(jobs[name],repetitions));
    }
  }
  for (const name of names) check(jobs[name],name);
  const median = values => [...values].sort((a,b)=>a-b)[Math.floor(values.length/2)];
  const medians = Object.fromEntries(names.map(k=>[k,median(samples[k])]));
  const speedup = Object.fromEntries(names.map(k=>[k,medians.three_js/medians[k]]));
  const lockfile = fs.readFileSync(path.join(unit,'Cargo.lock'),'utf8');
  const results = {
    benchmark:'sampleCurve, t in [0,1], original order and duplicate inputs retained',
    method:'One operation processes every selected row. Timed work includes JS iteration, argument passing or packing, all output allocations, the actual sampler, and reading every returned value. GC requested only between samples. Compilation, setup, validation and warmup excluded.',
    implementations:{
      three_js:'Original Three.js sampler, one JS call per curve',
      generated_scalar:'Generated Rattle Anything N-API wire, one native call per curve, alternate route disabled',
      raw_scalar:'Same generated N-API addon, direct numeric scalar export, one native call per curve',
      packed_batch:'Single custom N-API call per operation, fresh interleaved Float64Array input and Float64Array result, same Rust sampler in a serial loop'
    },
    host:{platform:process.platform, architecture:process.arch, cpu:os.cpus()[0].model, node:process.version, napi:process.versions.napi, rustc:execFileSync('rustc',['--version'],{encoding:'utf8'}).trim()},
    build:'Cargo release, generated base manifest with isolated three-rs math modules. One added batch export. No renderer.',
    sha256:{cases:digest(cases),sampler_js:digest(read('original/src/math/sample.js')),port_rs:digest(read('bridge/src/port.rs')),lock:digest(lockfile)},
    cases:{recording:recording.length,curves:curves.length,selected:n,interior:rows.filter(a=>a[0]>0&&a[0]<1).length,negative_zero_times:rows.filter(a=>Object.is(a[0],-0)).length,nonfinite_parameters:rows.filter(a=>!a.every(Number.isFinite)).length},
    validation:'Each implementation matches each recorded output under Object.is before warmup and after timing, including NaN and signed zeros. Aggregate checksums agree for every timed sample.',
    warmup_operations_per_method:warmups,operations_per_run:repetitions,measured_runs:runs,order,
    samples_ns_per_curve:samples,median_ns_per_curve:medians,relative_speed_vs_js:speedup,
    packed_speed_vs_generated:medians.generated_scalar/medians.packed_batch,
    packed_speed_vs_raw:medians.raw_scalar/medians.packed_batch
  };
  console.log(JSON.stringify(results,null,2));
} finally {
  fs.rmSync(scratch,{force:true,recursive:true});
}
