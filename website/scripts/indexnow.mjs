import { execFileSync } from 'node:child_process'
import { lastModified } from './last-modified.mjs'

const HOST = 'rustanything.ai'
const KEY = 'cba74ff0bb9ad2ae1b566d0e3979f47b'

async function submit(urls) {
  if (!urls.length) return console.log('indexnow: no pages to submit')
  const key = await fetch(`https://${HOST}/${KEY}.txt`)
  if (!key.ok || (await key.text()).trim() !== KEY) throw new Error('the key file is not live yet')
  const response = await fetch('https://api.indexnow.org/indexnow', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
    body: JSON.stringify({ host: HOST, key: KEY, urlList: urls }),
    signal: AbortSignal.timeout(20_000),
  })
  console.log(`indexnow: ${urls.length} pages, HTTP ${response.status} ${await response.text()}`.trim())
  if (!response.ok) throw new Error('IndexNow refused the request')
}

async function live() {
  const sitemap = await (await fetch(`https://${HOST}/sitemap.xml`)).text()
  return [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1])
}

function changedByLastCommit() {
  const date = execFileSync('git', ['log', '-1', '--format=%cs'], { encoding: 'utf8' }).trim()
  return Object.entries(lastModified())
    .filter(([path, modified]) => modified === date && path !== '/pro/setup')
    .map(([path]) => `https://${HOST}${path}`)
}

if (process.argv.includes('--after-build')) {
  if (process.env.WORKERS_CI_BRANCH === 'main') {
    await submit(changedByLastCommit()).catch((error) => console.warn(`indexnow: ${error.message}`))
  }
} else {
  await submit(await live())
}
