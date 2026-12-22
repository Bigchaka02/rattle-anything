import { expect, test } from '@playwright/test'
import { LOCALES } from '../lib/locales'
import { docPages } from '../scripts/pages.mjs'

test('all published pages, translations and search results resolve', async ({ page }) => {
  test.setTimeout(150_000)
  const routes = ['/', '/about', '/brand', '/verify', '/pro', '/pro/setup', '/privacy', '/terms', '/kvkk']
  for (const { code } of LOCALES) {
    if (code !== 'en') routes.push('/' + code)
    routes.push(...docPages(code).map((entry: { route: string }) => entry.route))
  }

  await page.route('**/*', (route) => {
    const source = new URL(route.request().url())
    return source.hostname === '127.0.0.1' ? route.continue() : route.abort()
  })
  await page.goto('/robots.txt')
  const errors = await page.evaluate(
    async ({ paths, locales }) => {
      const origin = 'https://rustanything.ai'
      const issues: string[] = []
      const ids = new Map<string, Set<string>>()
      const fragments: [string, string, string][] = []
      const expected = new Set(paths)
      const parser = new DOMParser()
      const sitemap = parser.parseFromString(await (await fetch('/sitemap.xml')).text(), 'application/xml')
      const indexed = new Set([...sitemap.querySelectorAll('loc')].map((node) => new URL(node.textContent!).pathname))
      let next = 0
      async function worker() {
        while (next < paths.length) {
          const path = paths[next++]
          const response = await fetch(path)
          const html = parser.parseFromString(await response.text(), 'text/html')
          if (!response.ok || !html.title || html.querySelectorAll('main h1').length !== 1)
            issues.push(`Invalid page ${path}`)
          if (html.querySelector('link[rel=canonical]')?.getAttribute('href') !== origin + path)
            issues.push(`Canonical ${path}`)
          if (indexed.has(path) === !!html.querySelector('meta[name=robots][content*=noindex]'))
            issues.push(`Sitemap ${path}`)
          ids.set(path, new Set([...html.querySelectorAll('[id]')].map((el) => el.id)))
          for (const a of html.querySelectorAll('a[href], link[hreflang]')) {
            const url = new URL(a.getAttribute('href')!, origin + path)
            if (url.origin !== origin) continue
            const target = url.pathname
            if (url.hash) fragments.push([path, target, url.hash.slice(1)])
            if (
              !expected.has(target) &&
              (target.startsWith('/docs/') || /^\/[a-z]{2}(-[a-z]{2})?\//.test(target) || a.hasAttribute('hreflang'))
            ) {
              issues.push(`${path} links to missing ${target}`)
            }
          }
        }
      }
      await Promise.all(Array.from({ length: 4 }, worker))
      for (const locale of locales) {
        const index = (await (await fetch(`/search-index.${locale}.json`)).json()) as {
          href: string
          headings: { slug: string }[]
        }[]
        for (const entry of index) {
          if (!expected.has(entry.href)) issues.push(`Unknown search result ${entry.href}`)
          for (const heading of entry.headings) fragments.push([locale, entry.href, heading.slug])
        }
      }
      for (const [source, target, slug] of fragments) {
        const anchors = ids.get(target)
        if (!anchors?.has(slug) && !anchors?.has(decodeURIComponent(slug))) {
          issues.push(`${source} links to missing ${target}#${slug}`)
        }
      }
      return issues
    },
    { paths: routes, locales: LOCALES.map((l) => l.code) },
  )
  expect(errors).toEqual([])
})

test('English-only pages redirect from every language', async ({ request }) => {
  for (const [from, to] of [
    ['/ja/pro', '/pro'],
    ['/zh-tw/brand', '/brand'],
    ['/tr/verify?from=old', '/verify?from=old'],
    ['/ta/about', '/about'],
  ]) {
    const response = await request.get(from, { maxRedirects: 0 })
    expect(response.status()).toBe(301)
    expect(response.headers().location).toBe(to)
  }
})

test('the sitemap dates its pages and the heading font is preloaded', async ({ request }) => {
  const sitemap = await (await request.get('/sitemap.xml')).text()
  expect(sitemap).toMatch(/\/docs\/introduction\/install<\/loc><lastmod>\d{4}-\d{2}-\d{2}<\/lastmod>/)
  const home = await (await request.get('/')).text()
  const font = home.match(/<link rel="preload" href="([^"]+\.woff2)" as="font"/)?.[1]
  expect(font).toBeTruthy()
  expect((await request.get(font!)).ok()).toBe(true)
})

test('the page outline is in the server HTML and stays hidden on pages without one', async ({ browser }) => {
  const context = await browser.newContext({ viewport: { width: 412, height: 823 }, javaScriptEnabled: false })
  const page = await context.newPage()
  await page.goto('/docs/introduction/install')
  await expect(page.locator('.toc-inline')).toBeVisible()
  await page.goto('/ko/docs/concepts/limits')
  await expect(page.locator('#main-content h2[id], #main-content h3[id]')).toHaveCount(0)
  await expect(page.locator('.toc-inline')).toBeHidden()
  await context.close()
})

test('the site sets no cookies and links to its legal pages', async ({ page, context }) => {
  await page.goto('/pro')
  for (const path of ['/privacy', '/terms', '/kvkk']) {
    await expect(page.locator(`footer a[href="${path}"]`)).toBeVisible()
  }
  for (const path of ['/privacy', '/terms', '/kvkk']) {
    await page.goto(path)
    await expect(page.locator('[data-island="components/site/Navbar"][data-hydrated]')).toBeVisible()
  }
  await expect(page.locator('main')).toHaveAttribute('lang', 'tr')
  expect(await context.cookies()).toEqual([])
})
