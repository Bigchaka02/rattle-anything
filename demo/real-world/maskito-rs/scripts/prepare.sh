#!/usr/bin/env bash
set -euo pipefail

COMMIT=5bb93e4045d1f3f3c3fd09f9628f298d094e1ac1
here="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:?usage: scripts/prepare.sh <empty folder>}"
node -e '
const [major, minor] = process.versions.node.split(".").map(Number)
if (major < 24 || (major === 24 && minor < 16)) {
  console.error(`Maskito needs Node >= 24.16 (its package.json "engines"); this is ${process.version}`)
  process.exit(1)
}'

git clone https://github.com/taiga-family/maskito "$dest"
cd "$dest"
git checkout --quiet "$COMMIT"
CYPRESS_INSTALL_BINARY=0 HUSKY=0 npm ci --ignore-scripts --no-audit --no-fund

mkdir -p projects/rust-adapter/src rust/maskito-rs
cp "$here/adapter/maskito.ts" projects/rust-adapter/src/maskito.ts
cp "$here/adapter/curated-inputs.mjs" projects/rust-adapter/curated-inputs.mjs
npx esbuild projects/rust-adapter/src/maskito.ts --bundle --format=esm --platform=node \
  --tsconfig=tsconfig.json --outfile=projects/rust-adapter/dist/maskito.mjs

(cd "$here" && tar --exclude=target --exclude='*.node' --exclude=.rattle-anything -cf - .) |
  (cd rust/maskito-rs && tar -xf -)
node projects/rust-adapter/curated-inputs.mjs > rust/maskito-rs/curated-inputs.jsonl
cd rust/maskito-rs
node -e '
const fs = require("fs")
const m = JSON.parse(fs.readFileSync("rattle-anything.json", "utf8"))
m.root = "../.."
fs.writeFileSync("rattle-anything.json", JSON.stringify(m, null, 2) + "\n")'
gunzip -kf cases.jsonl.gz
echo "ready: $dest/rust/maskito-rs"
