import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { REPO_ROOT, includedFiles } from './md-include.mjs'

const PAGE = /^website\/pages\/([^/]+)\/(.+?)(?:\.island\.tsx|\.md)$/
const PARTS = { index: ['website/components/landing/'], pro: ['website/components/pro/', 'website/lib/pro'] }
const DATE = /^\d{4}-\d{2}-\d{2}$/

const git = (...args) =>
  execFileSync('git', ['-c', 'core.quotePath=false', ...args], { cwd: REPO_ROOT, encoding: 'utf8', maxBuffer: 1 << 28 })

function routeOf(locale, page) {
  const rest = page === 'index' ? '' : `/${page.replace('pro-setup', 'pro/setup')}`
  return `${locale === 'en' ? '' : `/${locale}`}${rest}` || '/'
}

export function lastModified() {
  try {
    if (git('rev-parse', '--is-shallow-repository').trim() !== 'false') {
      if (!process.env.CI) return {}
      git('fetch', '--quiet', '--unshallow', '--filter=blob:none')
    }
    const dates = new Map()
    let date = ''
    for (const line of git('log', '--format=%cs', '--name-only', '--no-renames').split('\n')) {
      if (DATE.test(line)) date = line
      else if (line && !dates.has(line)) dates.set(line, date)
    }
    const pages = {}
    for (const file of git('ls-files', 'website/pages').split('\n')) {
      const match = PAGE.exec(file)
      if (!match || !dates.has(file) || match[2].endsWith('layout')) continue
      const parts = PARTS[match[2]] ?? []
      const included = file.endsWith('.md')
        ? includedFiles(readFileSync(join(REPO_ROOT, file), 'utf8')).map((f) => relative(REPO_ROOT, f).replaceAll('\\', '/'))
        : [...dates.keys()].filter((f) => parts.some((part) => f.startsWith(part)))
      pages[routeOf(match[1], match[2])] = [file, ...included].map((f) => dates.get(f) ?? '').sort().at(-1)
    }
    return pages
  } catch (error) {
    console.warn(`last-modified: the sitemap has no dates: ${error.message.split('\n')[0]}`)
    return {}
  }
}
