# What a port costs

`run.py` ports each unit in `manifest.toml` with `rattle-anything go --agent`, once per model and repeat, and records what it cost. Every agent turn runs through `agent.sh`, which calls `claude -p --output-format json` and appends the turn's tokens, dollars and agent time to a usage file. The runner then writes one row per port: case, function, the ported file and its non-blank lines, model, final stage, matched cases, measured speedup, tokens, dollars and wall time.

These rows are the ground truth for cost estimates. Without them, any "this port will cost N tokens" figure is a guess.

```sh
python3 -I evals/assess/run.py --dry-run --max-tokens 1
python3 -I evals/assess/run.py --max-tokens 40000000 --models claude-sonnet-5-5,claude-haiku-5-5 --repeats 2
```

`--max-tokens` is required. The runner checks the total before each port and stops once it is reached, so the last port can go over by up to one port's use. Dollars come from the `total_cost_usd` that Claude Code reports, which is the API list price; subscription plans are not billed per token.

Workspaces go to `~/rattle-anything-assess-work` by default (`--work`). Results go to `results/<date>.jsonl` and the per-turn usage to `results/<date>.usage.jsonl`.

Add a case with its source folder, a workload that runs the functions without stdin, and the functions to port. Keep sources small and public, and pin them so later runs compare like with like.
