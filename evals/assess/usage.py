"""Append one agent turn's token use to the ledger and print the agent's reply.

usage.py RESULT_JSON LEDGER RUN MODEL EXIT_STATUS
"""

import json
import sys
import time


def main(result_path, ledger, run, model, status):
    raw = open(result_path, encoding="utf-8").read()
    try:
        r = json.loads(raw)
    except json.JSONDecodeError:
        r = {}
    u = r.get("usage") or {}
    row = {
        "time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "run": run,
        "model": model,
        "exit": int(status),
        "input_tokens": u.get("input_tokens"),
        "output_tokens": u.get("output_tokens"),
        "cache_read_tokens": u.get("cache_read_input_tokens"),
        "cache_write_tokens": u.get("cache_creation_input_tokens"),
        "usd": r.get("total_cost_usd"),
        "turns": r.get("num_turns"),
        "agent_ms": r.get("duration_ms"),
        "parsed": bool(r),
    }
    with open(ledger, "a", encoding="utf-8") as f:
        f.write(json.dumps(row, sort_keys=True) + "\n")
    sys.stdout.write(r.get("result", raw) if r else raw)


if __name__ == "__main__":
    main(*sys.argv[1:6])
