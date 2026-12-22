import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import test from 'node:test'

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const script = path.join(root, 'scripts/npm-packages.mjs')
const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8')
const version = cargo.match(/^version = "(.*)"/m)?.[1]
assert.ok(version, 'Cargo.toml must declare a package version')

const platforms = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64']

function fixture(t, missing) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'npm-packages-'))
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }))
  const binDir = path.join(temp, 'in')
  const outDir = path.join(temp, 'out')
  fs.mkdirSync(binDir)
  fs.mkdirSync(outDir)
  fs.writeFileSync(path.join(outDir, 'previous-package'), 'previous build\n')
  for (const key of platforms) {
    if (key === missing) continue
    writeBinary(binDir, key)
  }
  return { binDir, outDir }
}

function writeBinary(binDir, key) {
  const exe = key.startsWith('win32-') ? 'rattle-anything.exe' : 'rattle-anything'
  const dir = path.join(binDir, `npm-${key}`)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, exe), `binary for ${key}\n`)
}

function run(binDir, outDir, bundle) {
  return spawnSync(process.execPath, [script, version, binDir, outDir, ...(bundle ? ['--bundle'] : [])], {
    cwd: root,
    encoding: 'utf8',
  })
}

function assertPackages(binDir, outDir, bundle) {
  const mainDir = path.join(outDir, 'rattle-anything')
  for (const key of platforms) {
    const exe = key.startsWith('win32-') ? 'rattle-anything.exe' : 'rattle-anything'
    const dir = bundle ? path.join(mainDir, 'binaries', key) : path.join(outDir, `rattle-anything-${key}`)
    assert.equal(fs.readFileSync(path.join(dir, exe), 'utf8'), `binary for ${key}\n`)
    if (!bundle) {
      assert.equal(JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8')).name, `rattle-anything-${key}`)
      assert.ok(fs.existsSync(path.join(dir, 'LICENSE-MIT')))
      assert.ok(fs.existsSync(path.join(dir, 'README.md')))
    }
  }

  const main = JSON.parse(fs.readFileSync(path.join(mainDir, 'package.json'), 'utf8'))
  if (bundle) {
    assert.equal(main.optionalDependencies, undefined)
    assert.ok(main.files.includes('binaries'))
  } else {
    assert.deepEqual(Object.keys(main.optionalDependencies).sort(), platforms.map((key) => `rattle-anything-${key}`).sort())
  }
}

for (const bundle of [false, true]) {
  for (const missing of [platforms[0], platforms.at(-1)]) {
    test(`preserves previous output and succeeds on retry when ${missing} is missing (bundle: ${bundle})`, (t) => {
      const { binDir, outDir } = fixture(t, missing)
      const failed = run(binDir, outDir, bundle)

      assert.notEqual(failed.status, 0)
      assert.match(failed.stderr, new RegExp(`missing binary for ${missing.replace('-', '\\-')}`))
      assert.equal(fs.readFileSync(path.join(outDir, 'previous-package'), 'utf8'), 'previous build\n')
      assert.deepEqual(fs.readdirSync(outDir), ['previous-package'])

      writeBinary(binDir, missing)
      const retried = run(binDir, outDir, bundle)
      assert.equal(retried.status, 0, retried.stderr)
      const expected = bundle ? [] : platforms.map((key) => path.join(outDir, `rattle-anything-${key}`))
      expected.push(path.join(outDir, 'rattle-anything'))
      assert.deepEqual(retried.stdout.trimEnd().split(/\r?\n/), expected)
      assert.equal(fs.existsSync(path.join(outDir, 'previous-package')), false)
      assertPackages(binDir, outDir, bundle)
    })
  }
}
