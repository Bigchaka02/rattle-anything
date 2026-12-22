// Use one local origin for both clients. Library versions come from the installed packages.
import { execFile, execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { once } from 'node:events'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'
import axios from 'axios'

process.chdir(fileURLToPath(new URL('.', import.meta.url)))
const report = new URL('../../website/content/pro-http.json', import.meta.url)
const statuses = [200, 204, 302, 304, 404, 429, 500]
const meta = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1']))
const reqwest = meta.packages.find(p => p.name === 'reqwest').version
execFileSync('cargo', ['build', '--locked'], { stdio: 'inherit' })
const exe = join(meta.target_directory, 'debug', process.platform === 'win32' ? 'pro-http-check.exe' : 'pro-http-check')
const hits = []
const server = createServer((request, response) => {
  const status = Number(request.url.slice(1))
  hits.push(status)
  // No Location header. A redirect would test the next response instead.
  response.writeHead(status).end()
})
server.listen(0, '127.0.0.1')
await once(server, 'listening')
try {
  const urls = statuses.map(status => `http://127.0.0.1:${server.address().port}/${status}`)
  const original = []
  for (const [i, url] of urls.entries()) {
    const result = await axios.get(url, { proxy: false, timeout: 5000 })
      .then(response => ({ response, accepted: true }), error => ({ response: error.response, accepted: false }))
    assert.equal(result.response?.status, statuses[i])
    original.push(result.accepted)
  }
  const { stdout } = await promisify(execFile)(exe, urls, { timeout: 45000 })
  const lines = stdout.trim().split(/\r?\n/)
  assert.deepEqual(hits, [...statuses, ...statuses])
  assert.equal(lines.length, statuses.length)
  const rows = lines.map((line, i) => {
    const [status, ...values] = line.split(' ')
    assert.equal(Number(status), statuses[i])
    assert.equal(values.length, 3)
    assert(values.every(v => v === 'true' || v === 'false'))
    const [raw, checked, strict] = values.map(v => v === 'true')
    return { status: Number(status), axios: original[i], raw, checked, strict }
  })
  assert(rows.some(r => r.raw !== r.axios))
  assert(rows.some(r => r.checked !== r.axios))
  assert(rows.every(r => r.strict === r.axios))
  const actual = { axios: axios.VERSION, reqwest, rows }
  if (process.argv.includes('--update')) writeFileSync(report, JSON.stringify(actual, null, 2) + '\n')
  else assert.deepEqual(actual, JSON.parse(readFileSync(report, 'utf8')))
  console.table(rows)
} finally {
  server.close()
}
