import { defineHandler } from 'void'
import { kv } from 'void/kv'
import { downloads } from '../lib/downloads.ts'

export function compact(n: number): string {
  if (n < 1000) return String(n)
  if (n < 1_000_000) return `${(n / 1000).toFixed(1).replace(/\.0$/, '')}k`
  return `${(n / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`
}

export const GET = defineHandler(async (c) => {
  const result = await downloads(kv)
  if (!result) {
    c.header('Cache-Control', 'no-store')
    return c.json({ schemaVersion: 1, label: 'downloads', message: 'unavailable', isError: true }, 502)
  }
  c.header('X-Downloads-Cache', result.state)
  c.header('X-Downloads-As-Of', new Date(result.at).toISOString())
  c.header('Cache-Control', result.state === 'stale' ? 'public, max-age=60' : 'public, max-age=3600')
  return c.json({
    schemaVersion: 1,
    label: 'downloads',
    message: compact(result.total),
    labelColor: '111111',
    color: 'b34a1a',
  })
})
