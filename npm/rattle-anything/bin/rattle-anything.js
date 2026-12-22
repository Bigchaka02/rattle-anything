#!/usr/bin/env node
'use strict'
const fs = require('node:fs')
const path = require('node:path')
const { spawnSync } = require('node:child_process')

const musl =
  process.platform === 'linux' && !(process.report?.getReport()?.header?.glibcVersionRuntime)
const key = `${process.platform}-${process.arch}${musl ? '-musl' : ''}`
const exe = process.platform === 'win32' ? 'rattle-anything.exe' : 'rattle-anything'

const bundled = !require('../package.json').optionalDependencies
function find() {
  // A bundled release must never pick up another version from a sibling package.
  if (bundled) {
    const local = path.join(__dirname, '..', 'binaries', key, exe)
    return fs.existsSync(local) ? local : null
  }
  try {
    const dir = path.dirname(require.resolve(`rattle-anything-${key}/package.json`))
    const bin = path.join(dir, exe)
    if (fs.existsSync(bin)) return bin
  } catch {}
  return null
}

const bin = find()
if (!bin) {
  const known = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64'].includes(key)
  if (!known) {
    console.error(
      `rattle-anything: no prebuilt binary for ${key}${musl ? ' (the Linux binaries need glibc)' : ''}.\n` +
        'Install it with Cargo instead: cargo install --git https://github.com/Bigchaka02/rattle-anything',
    )
  } else if (bundled) {
    console.error(`rattle-anything: missing bundled binary for ${key}. Reinstall rattle-anything.`)
  } else {
    console.error(
      `rattle-anything: the binary package rattle-anything-${key} is not installed. ` +
        'Install rattle-anything again without --omit=optional or --no-optional, or run: cargo install --git https://github.com/Bigchaka02/rattle-anything',
    )
  }
  process.exit(1)
}

const result = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' })
if (result.error) {
  console.error(`rattle-anything: ${result.error.message}`)
  process.exit(1)
}
if (result.signal) {
  process.kill(process.pid, result.signal)
}
process.exit(result.status ?? 1)
