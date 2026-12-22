import assert from 'node:assert/strict'
import test from 'node:test'
import {sweep, summarizeSweep} from '../src/batch_sweep.mjs'

function fixture(n) {
  const expected = Array.from({length: n}, (_, i) => i * 2)
  return {
    rows: expected.map((_, i) => [i]),
    expected,
    original: x => x * 2,
    batch: (rows, start, end) => rows.slice(start, end).map(([x]) => x * 2),
    minMs: 0.1,
  }
}

test('only a sustained crossover qualifies, with both trial wins and median speedup', () => {
  const at = (size, ratios) => ({
    size, samples: ratios.map(original_ns => ({original_ns, batch_ns: 100})),
  })
  const fast = at(1, [120, 120, 120, 120, 120])
  const noisy = at(2, [99, 100, 160, 120, 140])
  const marginal = at(5, [101, 104, 104, 104, 130])
  const boundary = at(10, [90, 101, 105, 105, 110])
  const large = at(20, [110, 120, 120, 120, 120])
  const result = summarizeSweep(21, [fast, noisy, marginal, boundary, large])
  assert.deepEqual(result.rows.map(r => r.wins), [5, 3, 5, 4, 5])
  assert.equal(result.recommended_size, 10)
  assert.equal(summarizeSweep(21, [fast, noisy]).recommended_size, null)
  assert.equal(summarizeSweep(21, [fast, marginal]).recommended_size, null)
  assert.equal(summarizeSweep(21, [fast, large]).recommended_size, 1)
  for (const rows of [[], [large, fast], [fast, fast], [{...fast, size: 0}], [{...large, size: 22}]])
    assert.throws(() => summarizeSweep(21, rows), RangeError)
  assert.throws(() => summarizeSweep(0, [fast]), RangeError)
})

test('paired ratios are aggregated independently of the two timing medians', () => {
  const samples = [[2, 1], [3, 2], [100, 98], [130, 60], [1000, 900]]
    .map(([original_ns, batch_ns]) => ({original_ns, batch_ns}))
  const [r] = summarizeSweep(10, [{size: 2, samples}]).rows
  assert.equal(r.original_ns, 100)
  assert.equal(r.batch_ns, 60)
  assert.equal(r.speedup, 1.5)
  assert.throws(() => summarizeSweep(10, [{size: 2, samples: []}]), /timings/)
  for (const [original_ns, batch_ns] of [[Number.MAX_VALUE, 0.1], [Number.MIN_VALUE, 100]]) {
    samples[2] = {original_ns, batch_ns}
    assert.throws(() => summarizeSweep(10, [{size: 2, samples}]), /finite speedup/)
  }
  samples[2].batch_ns = Infinity
  assert.throws(() => summarizeSweep(10, [{size: 2, samples}]), /timings/)
})

test('default sizes include the entire recording, with no duplicate endpoint', async () => {
  const sizes = result => result.rows.map(r => r.size)
  assert.deepEqual(sizes(await sweep(fixture(1))), [1])
  assert.deepEqual(sizes(await sweep({...fixture(20), sizes: []})), [1, 2, 5, 10, 20])
  assert.deepEqual(sizes(await sweep(fixture(27))), [1, 2, 5, 10, 20, 27])
})

test('every pass covers the same ordered cases, including the short final batch', async () => {
  const input = fixture(7)
  let next = 0
  const sizes = Object.freeze([7, 3])
  const result = await sweep({...input, sizes, batch(rows, start, end) {
    assert.equal(start, next)
    assert.ok(end > start && end <= rows.length)
    next = end % rows.length
    return Float64Array.from(input.batch(rows, start, end))
  }})
  assert.equal(next, 0)
  assert.equal(result.cases, 7)
  assert.equal(result.trials, 5)
  assert.deepEqual(result.rows.map(r => [r.size, r.tail]), [[3, 1], [7, 0]])
  for (const row of result.rows) {
    assert.equal(row.samples.length, 5)
    for (const s of row.samples) {
      assert.ok(Number.isFinite(s.original_ns) && s.original_ns > 0)
      assert.ok(Number.isFinite(s.batch_ns) && s.batch_ns > 0)
    }
  }
})

test('trials alternate order with an event loop turn between complete pairs', async () => {
  const turns = []
  let order = ''
  function mark(path) {
    if (!order) setImmediate(() => {
      turns.push(order)
      order = ''
    })
    if (!order.endsWith(path)) order += path
  }
  await sweep({...fixture(1),
    original() { mark('S'); return 0 },
    batch() { mark('B'); return [0] },
  })
  // The first turn is preflight and warmup. The next five are timed pairs.
  assert.deepEqual(turns.slice(1), ['SB', 'BS', 'SB', 'BS', 'SB'])
})

test('wrong results, lengths, asynchronous callbacks and late drift fail closed', async () => {
  const input = {...fixture(3), sizes: [2]}
  await assert.rejects(() => sweep({...input, original: x => x}), /original mismatch at case 2/)
  await assert.rejects(() => sweep({...input, batch: () => [0, 2]}), /1 result at case 3/)
  await assert.rejects(() => sweep({...input, batch: () => [0, 3]}), /mismatch at case 2/)
  await assert.rejects(() => sweep({...input, batch: () => ({length: 2})}), /must return/)
  await assert.rejects(() => sweep({...input, batch: async () => [0, 2]}), /must return/)
  await assert.rejects(() => sweep({...input, original: async x => x * 2}), /original mismatch/)
  let calls = 0
  await assert.rejects(() => sweep({...fixture(1), batch: () => [++calls === 3 ? 1 : 0]}), /mismatch/)
})

test('only declared boolean batches decode bytes 0 and 1', async () => {
  const input = {
    rows: [[true], [false]], expected: [true, false], sizes: [2], minMs: 0.1,
    original: x => x, batch: () => Uint8Array.of(1, 0),
  }
  await assert.rejects(() => sweep(input), /mismatch at case 1/)
  assert.equal((await sweep({...input, booleanBytes: true})).cases, 2)
  for (const bytes of [[0, 0], [1, 1], [2, 0], [1, 2]]) {
    await assert.rejects(() => sweep({...input, booleanBytes: true, batch: () => Uint8Array.from(bytes)}), /mismatch/)
  }
})

test('Object.is equality includes NaN and distinguishes signed zero', async () => {
  const input = {
    rows: [[NaN], [-0], [true], ['text']], expected: [NaN, -0, true, 'text'], minMs: 0.1,
    original: x => x, batch: (rows, start, end) => rows.slice(start, end).map(([x]) => x),
  }
  assert.equal((await sweep(input)).cases, 4)
  await assert.rejects(() => sweep({...input, sizes: [4], batch: () => [NaN, 0, true, 'text']}), /case 2/)
})

test('invalid input or unsafe timing requests fail before either path runs', async () => {
  const input = {...fixture(18), original: () => assert.fail(), batch: () => assert.fail()}
  for (const sizes of [[0], [-1], [19], [1, 1], [1.5], ['1'], [NaN], null, Array(17).fill(1)])
    await assert.rejects(() => sweep({...input, sizes}), RangeError)
  for (const minMs of [0, -1, 10001, Infinity, NaN, '1'])
    await assert.rejects(() => sweep({...input, minMs}), RangeError)
  for (const args of [{rows: []}, {expected: []}, {rows: Array(18)}, {expected: Array(18)},
    {rows: [[{}]], expected: [1]}, {rows: [[1]], expected: [null]}])
    await assert.rejects(() => sweep({...input, ...args}), TypeError)
})

test('the published Three-rs table can be recomputed from all 150 paired trials', async () => {
  const {readFile} = await import('node:fs/promises')
  const runs = JSON.parse(await readFile(new URL('../website/content/three-rs-sweeps.json', import.meta.url), 'utf8'))
  assert.equal(runs.length, 3)
  for (const run of runs) {
    const result = run.result
    assert.equal(run.check_only, false)
    assert.equal(run.cases.selected, 600)
    assert.equal(result.cases, run.cases.selected)
    assert.equal(result.recommended_size, 50)
    assert.deepEqual(result.rows.map(row => row.size), [1,2,5,10,20,50,100,200,300,600])
    assert.deepEqual(summarizeSweep(result.cases, result.rows), result)
    assert.equal(run.sha256.driver, runs[0].sha256.driver)
    assert.equal(run.sha256.cases, runs[0].sha256.cases)
  }
  const wins = size => runs.reduce((sum, run) => sum + run.result.rows.find(r => r.size === size).wins, 0)
  const guide = await readFile(new URL('../docs/examples/three-rs/README.md', import.meta.url), 'utf8')
  const table = guide.split('\n').filter(l => /^\| \d+ \| .* \/ 15 \|$/.test(l))
  assert.deepEqual(table, runs[0].result.rows.map(({size}, i) => {
    const ratios = runs.map(run => run.result.rows[i].speedup.toFixed(2) + '×')
    return '| ' + [size, ...ratios, wins(size) + ' / 15'].join(' | ') + ' |'
  }))
  assert.equal(wins(20), 2)
  assert.equal(wins(50), 14)
  assert.equal(wins(600), 15)
})

test('Three-rs case study pairs the original and Rust reports for each adapter', async () => {
  const {readFile} = await import('node:fs/promises')
  const load = async name => JSON.parse(await readFile(
    new URL(`../docs/examples/three-rs/evidence/${name}.json`, import.meta.url), 'utf8'))
  const guide = await readFile(new URL('../docs/examples/three-rs/README.md', import.meta.url), 'utf8')
  for (const name of ['math', 'native', 'shadows']) {
    const original = await load(name + '-original')
    const replay = await load(name + '-rust')
    assert.equal(original.side, 'original')
    assert.equal(replay.side, 'rust')
    assert.match(original.sha256, /^[0-9a-f]{64}$/)
    assert.equal(replay.sha256, original.sha256)
    assert.deepEqual(replay.functions, original.functions)
    assert.ok(original.cases > 0 && original.functions.length > 0)
    for (const report of [original, replay]) {
      assert.equal(report.passed, true)
      assert.deepEqual(report.missing, [])
    }
    assert.equal(replay.matched, original.cases)
    assert.equal(replay.cases, original.cases)
    const count = original.cases.toLocaleString('en-US')
    const row = guide.split('\n').find(line => line.includes(`(evidence/${name}-original.json)`))
    assert.ok(row?.includes(`| ${count} / ${count} |`) && row.includes(`(evidence/${name}-rust.json)`))
  }
  const gate = await load('math-gate-summary')
  assert.equal(gate.passed, true)
  assert.equal(gate.behavior.matched, (await load('math-rust')).matched)
  assert.equal(gate.held_out.failed, 0)
  assert.ok(guide.includes(`${gate.held_out.fresh} fresh and ${gate.held_out.perturbed} perturbed`))
})

test('Three-rs lighting replay catches drift after frame zero', async () => {
  const {readFile} = await import('node:fs/promises')
  const data = JSON.parse(await readFile(new URL('../docs/examples/three-rs/evidence/lights.json', import.meta.url), 'utf8'))
  assert.equal(data.length, 384)
  for (const [i, sample] of data.entries()) {
    assert.equal(sample.frame, i % 192)
    assert.equal(sample.version, i < 192 ? 'before' : 'fixed')
    assert.ok(Number.isInteger(sample.different) && sample.different >= 0 && sample.different <= 100000)
    assert.equal(sample.different < 100, i === 0 || i >= 192)
  }
  assert.equal(data[48].different, 4346)
})

test('Three-rs CPU timings in the guide follow the archived medians', async () => {
  const {readFile} = await import('node:fs/promises')
  const read = name => readFile(new URL('../docs/examples/three-rs/' + name, import.meta.url), 'utf8')
  const guide = await read('README.md')
  const rows = JSON.parse(await read('evidence/m4.json'))
  for (const name of ['cloth', 'parse']) {
    const row = rows.find(r => r.name === name)
    assert.equal(row.pairs, 12)
    assert.ok(guide.includes(row.js[0].toFixed(2) + ' ms in Node and ' + row.rs[0].toFixed(2) + ' ms in Rust'))
  }
})
