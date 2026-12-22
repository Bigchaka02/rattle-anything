import { defineHandler } from 'void'

export const GET = defineHandler((c) => {
  const origin = new URL(c.req.url).origin
  return c.text(`User-agent: *\nAllow: /\nContent-Signal: search=yes, ai-input=yes, ai-train=no\nAgentmap: https://rustanything.ai/.well-known/ai-catalog.json\n\nSitemap: ${origin}/sitemap.xml\n`)
})
