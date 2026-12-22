const FIRST_DAY = '2026-11-01'
const DAY = 86_400_000
const HOUR = 3600_000
const RETENTION = 7 * DAY
const KEY = 'badge:downloads:v1'
const day = (t: number) => new Date(t).toISOString().slice(0, 10)

type Snapshot = { total: number; at: number }
type Store = {
  get(key: string): Promise<unknown>
  put(key: string, value: Snapshot, options: { ttl: number }): Promise<unknown>
}

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
}

function valid(value: unknown, now: number): value is Snapshot {
  if (!value || typeof value !== 'object') return false
  const { total, at } = value as Partial<Snapshot>
  return count(total) && count(at) && at <= now && now - at < RETENTION
}

async function read(source: 'crates.io' | 'npm', url: string, signal: AbortSignal) {
  let failure = 'network'
  try {
    const res = await fetch(url, {
      signal,
      headers: { 'User-Agent': 'rustanything.ai downloads badge (https://rustanything.ai)' },
    })
    if (!res.ok) {
      failure = String(res.status)
      await res.body?.cancel()
      throw new Error()
    }
    failure = 'invalid response'
    const data = await res.json() as { downloads?: number; crate?: { downloads?: number } }
    const n = source === 'npm' ? data?.downloads : data?.crate?.downloads
    if (!count(n)) throw new Error()
    return n
  } catch {
    console.warn('downloads badge', source, signal.aborted ? 'timeout' : failure)
    return null
  }
}

async function npmTotal(end: number, signal: AbortSignal) {
  let total = 0
  for (let start = Date.parse(FIRST_DAY); start <= end; start += 500 * DAY) {
    const until = Math.min(start + 499 * DAY, end)
    const n = await read('npm', `https://api.npmjs.org/downloads/point/${day(start)}:${day(until)}/rust-anything`, signal)
    if (n === null) return null
    total += n
  }
  return total
}

export async function downloads(store: Store, now = Date.now()) {
  let previous: Snapshot | undefined
  try {
    const saved = await store.get(KEY)
    if (valid(saved, now)) {
      if (now - saved.at < HOUR) return { ...saved, state: 'cached' }
      previous = saved
    }
  } catch {
    console.warn('downloads badge cache read failed')
  }

  // Bound the whole refresh, including response bodies and subsequent npm windows.
  const signal = AbortSignal.timeout(3500)
  const [crates, npm] = await Promise.all([
    read('crates.io', 'https://crates.io/api/v1/crates/rust-anything', signal),
    npmTotal(now, signal),
  ])
  if (crates === null || npm === null || !count(crates + npm)) {
    return previous ? { ...previous, state: 'stale' } : null
  }

  // A partial refresh must never overwrite or extend the last complete result.
  const snapshot = { total: crates + npm, at: now }
  try {
    await store.put(KEY, snapshot, { ttl: RETENTION / 1000 })
  } catch {
    console.warn('downloads badge cache write failed')
  }
  return { ...snapshot, state: 'fresh' }
}
