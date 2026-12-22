import { defineConfig } from '@playwright/test'

const baseURL = 'http://127.0.0.1:4372'

export default defineConfig({
  testDir: './tests',
  outputDir: './.void/test-results',
  use: { baseURL, reducedMotion: 'reduce' },
  webServer: {
    command: 'npm run preview -- --host 127.0.0.1 --port 4372',
    url: baseURL,
    timeout: 60_000,
  },
})
