#!/bin/sh
set -eu
if [ -f void.json ]; then
  state=$(mktemp -d)
  (cd agent/worker && worker-build --release)
  printf 'AGENT_SECRET=%s\n' "$(openssl rand -hex 32)" > agent/worker/.dev.vars
  npx --yes wrangler@4.171.1 d1 migrations apply DB --local --persist-to "$state" --config agent/worker/wrangler.jsonc
  set -- dev --config dist/ssr/wrangler.json --config agent/worker/wrangler.jsonc --persist-to "$state"
else
  set -- pages dev dist/erkamyaman-dev/browser --compatibility-date=2026-02-24
fi
npx --yes wrangler@4.171.1 "$@" --port 8765 > /tmp/agent-worker.log 2>&1 &
worker=$!
trap 'kill "$worker" 2>/dev/null || true' EXIT
curl --retry 25 --retry-delay 2 --retry-connrefused -fsS http://127.0.0.1:8765/robots.txt || { tail /tmp/agent-worker.log; exit 1; }
node scripts/agents/check.mjs http://127.0.0.1:8765 --all
if [ -f void.json ]; then
  node scripts/agents/check-a2a.mjs http://127.0.0.1:8765
fi
