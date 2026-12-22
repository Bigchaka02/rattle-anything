"""Port each manifest unit with `rattle-anything go` and record what it cost.

Every agent turn goes through agent.sh, which appends its tokens and dollars to a ledger.
One row per port goes to --out: the case, the function, the ported file and its non-blank
lines, the model, the final stage, rounds, tokens, dollars and wall time. A run stops before
the next port once the spend cap is reached.

  python3 -I evals/assess/run.py --max-tokens 40000000 --models claude-sonnet-5-5,claude-haiku-5-5 \\
      --repeats 2 --work ~/assess-work --out evals/assess/results/2026-12-18.jsonl
  python3 -I evals/assess/run.py --dry-run --max-tokens 1
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOKEN_FIELDS = ("input_tokens", "output_tokens", "cache_read_tokens", "cache_write_tokens")


def units(manifest):
    data = tomllib.loads(Path(manifest).read_text(encoding="utf-8"))
    for case in data["case"]:
        for fn in case["functions"]:
            yield case, fn


def loc(path):
    return sum(1 for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip())


def spent(ledger, run=None):
    total = {k: 0 for k in TOKEN_FIELDS}
    usd, turns = 0.0, 0
    if not Path(ledger).exists():
        return total, usd, turns
    for line in Path(ledger).read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        if run is not None and row.get("run") != run:
            continue
        for k in TOKEN_FIELDS:
            total[k] += row.get(k) or 0
        usd += row.get("usd") or 0.0
        turns += 1
    return total, usd, turns


def port(args, case, fn, model, repeat, ledger):
    run = f"{case['name']}:{fn}:{model}:{repeat}"
    ws = Path(args.work).expanduser() / run.replace(":", "_")
    if ws.exists():
        shutil.rmtree(ws)
    shutil.copytree((HERE / case["source"]).resolve(), ws)
    dest = ws / case.get("workload_dest", Path(case["workload_file"]).name)
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(HERE / case["workload_file"], dest)
    for name, src in case.get("extra_files", {}).items():
        shutil.copy(HERE / src, ws / name)
    env = dict(os.environ, ASSESS_LEDGER=str(ledger), ASSESS_RUN=run, ASSESS_MODEL=model, ASSESS_SOURCE=str(ws))
    cmd = [args.rattle_anything, "go", "--json", "--lang", case["lang"], "--function", fn,
           "--rounds", str(args.rounds), "--agent", str(HERE / "agent.sh"), "--", *case["workload"]]
    started = time.monotonic()
    p = subprocess.run(cmd, cwd=ws, env=env, capture_output=True, text=True, timeout=args.timeout)
    wall = round(time.monotonic() - started, 1)
    (ws / "go.log").write_text(p.stderr, encoding="utf-8")
    try:
        outcome = json.loads(p.stdout)
    except json.JSONDecodeError:
        outcome = {}
    tokens, usd, turns = spent(ledger, run)
    file = (outcome.get("pick") or {}).get("file")
    source = HERE / case["source"] / file if file else None
    return {
        "run": run, "case": case["name"], "lang": case["lang"], "function": fn,
        "source_file": file, "source_loc": loc(source) if source and source.is_file() else None,
        "model": model, "repeat": repeat,
        "stage": outcome.get("stage", f"exit {p.returncode}"),
        "cases": outcome.get("cases"), "matched": outcome.get("matched"),
        "speedup": outcome.get("speedup"), "agent_turns": turns,
        **tokens, "tokens": sum(tokens.values()), "usd": round(usd, 4), "wall_s": wall,
        "workspace": str(ws), "error": None if outcome.get("stage") else (p.stderr.strip().splitlines() or [""])[-1][:300],
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--manifest", default=str(HERE / "manifest.toml"))
    ap.add_argument("--models", default="default", help="comma-separated --model values for claude")
    ap.add_argument("--repeats", type=int, default=1)
    ap.add_argument("--rounds", type=int, default=3)
    ap.add_argument("--max-tokens", type=int, required=True, help="stop before the next port past this total")
    ap.add_argument("--work", default=str(Path.home() / "rattle-anything-assess-work"))
    ap.add_argument("--out", default=str(HERE / "results" / f"{time.strftime('%Y-%m-%d')}.jsonl"))
    ap.add_argument("--rattle-anything", default="rattle-anything")
    ap.add_argument("--timeout", type=int, default=3600)
    ap.add_argument("--only", help="run only ports whose case:function starts with this")
    ap.add_argument("--dry-run", action="store_true", help="list the ports and exit")
    args = ap.parse_args()

    plan = [(c, f, m.strip(), r) for c, f in units(args.manifest)
            for m in args.models.split(",") for r in range(1, args.repeats + 1)
            if not args.only or f"{c['name']}:{f}".startswith(tuple(args.only.split(",")))]
    if args.dry_run:
        for c, f, m, r in plan:
            print(f"{c['name']}:{f} model={m} repeat={r}")
        print(f"{len(plan)} ports")
        return 0
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)
    ledger = out.with_suffix(".usage.jsonl")
    for c, f, m, r in plan:
        used = sum(spent(ledger)[0].values())
        if used >= args.max_tokens:
            print(f"spend cap reached: {used} tokens used, cap {args.max_tokens}", file=sys.stderr)
            return 3
        row = port(args, c, f, m, r, ledger)
        with out.open("a", encoding="utf-8") as fh:
            fh.write(json.dumps(row, sort_keys=True) + "\n")
        print(f"{row['run']}: {row['stage']}, {row['tokens']} tokens, ${row['usd']}, {row['wall_s']} s")
    return 0


if __name__ == "__main__":
    sys.exit(main())
