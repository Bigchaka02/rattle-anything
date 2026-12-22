import assert from 'node:assert/strict'
import test from 'node:test'
import { kv } from 'void/kv'
import { GET } from '../routes/badge-downloads.json.ts'

const now = Date.parse('2026-12-16T21:00:00Z')
const hour = 3_600_000
const previous = { total: 34124, at: now - hour }

function setup(t, saved, response) {
  t.mock.method(Date, 'now', () => now)
  const warn = t.mock.method(console, 'warn', () => {})
  const get = t.mock.method(kv, 'get', async () => saved)
  const put = t.mock.method(kv, 'put', async () => {})
  const fetch = t.mock.method(globalThis, 'fetch', async (url, { signal }) => {
    const npm = url.startsWith('https://api.npmjs.org/')
    return response?.(npm, signal) ?? Response.json(npm ? { downloads: 21842 } : { crate: { downloads: 12282 } })
  })
  return { warn, get, put, fetch }
}

function badge() {
  const headers = {}
  return GET({
    header: (name, value) => { headers[name] = value },
    json: (body, status = 200) => ({ status, headers, body }),
  })
}

test('store only the combined count, reuse it for one hour', async t => {
  const { get, put, fetch } = setup(t)
  const first = await badge()
  assert.equal(first.body.message, '34.1k')
  assert.equal(first.headers['X-Downloads-Cache'], 'fresh')
  const [key, sample, options] = put.mock.calls[0].arguments
  assert.equal(key, get.mock.calls[0].arguments[0])
  assert.deepEqual(sample, { total: 34124, at: now })
  assert.equal(options.ttl, 604800)
  get.mock.mockImplementation(async () => sample)
  const cached = await badge()
  assert.equal(cached.headers['X-Downloads-Cache'], 'cached')
  assert.deepEqual(cached.body, first.body)
  assert.equal(fetch.mock.callCount(), 2)
})

for (const [name, npm, fail] of [
  ['429', false, () => new Response(null, { status: 429 })],
  ['503', true, () => new Response(null, { status: 503 })],
  ['network', false, () => { throw Error('private detail') }],
  ['invalid response', true, () => Response.json({ downloads: -1 })],
  ['invalid response', false, () => new Response('not JSON')],
  ['timeout', true, signal => { signal.throwIfAborted() }],
]) {
  test(`${npm ? 'npm' : 'crates.io'} ${name} keeps the last complete snapshot`, async t => {
    if (name === 'timeout') t.mock.method(AbortSignal, 'timeout', () => AbortSignal.abort())
    const { put, warn } = setup(t, previous, (isNpm, signal) => isNpm === npm ? fail(signal) : undefined)
    const result = await badge()
    assert.equal(result.status, 200)
    assert.equal(result.body.message, '34.1k')
    assert.equal(result.headers['X-Downloads-Cache'], 'stale')
    assert.equal(result.headers['X-Downloads-As-Of'], new Date(previous.at).toISOString())
    assert.equal(result.headers['Cache-Control'], 'public, max-age=60')
    assert.equal(put.mock.callCount(), 0)
    assert.deepEqual(warn.mock.calls[0].arguments, ['downloads badge', npm ? 'npm' : 'crates.io', name])
  })
}

test('no usable history never produces a partial count', async t => {
  const { get, put } = setup(t, null, npm => npm ? new Response(null, { status: 502 }) : undefined)
  for (const saved of [null, { total: -1, at: now }, { total: 100, at: now - 168 * hour }]) {
    get.mock.mockImplementation(async () => saved)
    const result = await badge()
    assert.equal(result.status, 502)
    assert.equal(result.body.isError, true)
    assert.equal(result.headers['Cache-Control'], 'no-store')
  }
  assert.equal(put.mock.callCount(), 0)
})

test('cache outage cannot break a successful fetch', async t => {
  const { get, put } = setup(t)
  for (const method of [get, put]) method.mock.mockImplementation(async () => { throw Error() })
  assert.equal((await badge()).body.message, '34.1k')
})
