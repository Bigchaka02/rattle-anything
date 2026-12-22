# Rollout

How to move real traffic from the original to the port, so that every step can be undone, and
which check stops each way a defect ships. Writing the port is in the
[porting guide](porting-guide.md). Back to the [README](../README.md).

Shopify moved its storefront from Ruby to Rust shop by shop, through routing rules on its edge
proxy, and every rule could be withdrawn
([90 days to Black Friday](https://shopify.engineering/rust)). The practices below are theirs;
the commands are where Rattle Anything does the same for your app. Rattle Anything does not route
production traffic itself: percentage splits and canaries belong to your load balancer or proxy.

## Strangler fig at the router

Put one router in front of both systems and move one piece at a time: the new system grows
around the old one until nothing is left to route to it. For a whole app, the Rust front door is
that router: it owns the entry point and hands every command or route no unit answers yet to the
original. `app wire` moves one unit, `app replay` must stay at 100% after each move, and the
fallback rate only goes down ([Port a whole app](whole-apps.md)). For a single unit, `enable`
rebinds the original's functions to Rust in place (TS/JS, Python, PowerShell); for the other
languages, the shadow module or the generated wrapper takes the original's place.

## Every move is an undoable rule

A traffic move that cannot be withdrawn in seconds is a risk on its own. With Rattle Anything:

- `RATTLE_ANYTHING_UNIT_<NAME>=original` sends one unit back to the original, in the front door and
  in every shadow module but C's, with no rebuild;
- `RATTLE_ANYTHING_MODE=old` turns Rust off for a shadow module, and `shadow` runs both and returns
  the original's answer;
- `disable <crate>` removes the block `enable` added, byte for byte;
- `log <repo>` lists every switch on or off, wire, lift and gate result from `rust/audit.jsonl`.

These switches change which code answers. They do not undo data.

## Data a rollback does not cover

Files, database rows, caches and queued messages the port has already written stay as the port
wrote them. After a switch back, the original reads them, and it may crash on them or read them
wrong. `app replay` does not check this: every CLI case starts from the same
snapshot, so no case reads what another build wrote, and a server is replayed with one build from
start to end. A port can pass every case and still write a file the original cannot read, most
easily where a normalizer hides the difference: `--normalize timestamps` accepts a time written in
another format.

For a CLI recorded with `--fresh`, `app handoff` tries both directions with the recorded cases:

```sh
rattle-anything app handoff . --build rust/app/target/release/app
```

It reports the build reading what the original wrote (your rollout) and the original reading what
the build wrote (your rollback), and exits 1 on a difference. It is a sample: one write, then one
read, with the values the recorded cases write
([what it covers](whole-apps.md#check-that-both-versions-read-each-others-files)).

For a server, for data it cannot reach, and for a longer history, try both directions by hand on a
copy of the data before a command or route that writes goes live. For a CLI that keeps its notes in
`data/`:

```sh
mkdir handoff && cp -R data handoff/ && cd handoff
../rust/app/target/release/app add "from the port"     # the port writes
python3 ../journal.py last                             # the original reads it: your rollback
python3 ../journal.py add "from the original"          # the original writes
../rust/app/target/release/app last                    # the port reads it: your rollout
```

Do it for every command that writes, each followed by every command that reads the same data, and
compare with the original reading its own writes. A few pairs that work do not show that all of
them do.

- While a rollback is still possible, keep the port writing the original's format. Change the
  format after the original is gone.
- Take a backup before the port's first live write, and note the time. Switching back does not
  repair a wrong row, and the time tells you which rows to look at.
- An email, a webhook or a charge the port sent cannot be taken back either.

## Pin each session to one side

Shopify hashed each buyer's session to pick its renderer, so a buyer stays on one side for the
whole visit. A user who sees the old system on one page and the new one on the next can hit a
difference no single request shows (a cart, a page of results, a form in two steps). When you
split traffic, hash a stable key (session, user or tenant id) at the router, never pick per
request.

## Exercise the kill switch before anything moves

Shopify tested its kill switches with a Ruby process standing in for Rust before any real traffic
moved. Before the first unit goes live:

- run the way back once: `enable`, then `disable`, and check that `git diff` shows nothing;
- send a wired unit back and replay:
  `app replay . --build "env RATTLE_ANYTHING_UNIT_<NAME>=original rust/app/target/release/app"`
  must still pass;
- write down who flips it, where, and how long it takes.

## Rehearse a failover on purpose

In its eleventh week Shopify failed traffic over from Rust to Ruby and back on purpose, and ran a
Game Day on its recovery steps with its site reliability engineers. A way back that has only ever
been tested in a quiet moment will surprise you in a loud one. Schedule one: send a live unit back
to the original under real load, watch errors and latency, and move it forward again.

## Mirror read-only traffic before moving it

Shopify's proxy copied read-only requests to Rust while Ruby answered the buyer, more than 50
million of them, and the differences became specs. A copy goes only where it can be served
correctly, or it is not sent: copies once went to a region that could not read the shop's data,
and every one of them failed for a reason that had nothing to do with the port.

- `shadow` does this for a unit inside the app: the caller gets the original's result, and the
  Rust result is compared. For TS/JS and Python, `--sample` compares a share of calls, `--until`
  stops comparing after a day, and `--side-effects` keeps the port away from exports that write,
  send or charge. `RATTLE_ANYTHING_SHADOW_JOURNAL=<file>` logs each mismatching function call, and
  `fuzz --journal <file> --keep` keeps the ones the original answers the same twice and the port
  gets wrong as recorded cases. A mismatch in a class method or constructor is printed but not
  journaled. Load a TS/JS or Python shadow only while the unit is off (`disable`): after `enable` the
  original's file runs Rust itself, so those calls are counted as `alreadyRust` (`already_rust` in
  Python) with a warning, not as compared. Shadow modules generated by 6.3 or earlier do not notice
  this: generate them again.
- `app shadow` does it for a server: a proxy answers each client from the original, sends the
  same request to the build afterwards, compares the answers, and logs each mismatch to
  `rust/app-cases/shadow/mismatches.jsonl`. The build's outbound HTTP and mail go to local sinks,
  and its files to a fresh copy. A database the build reaches over the network is not isolated:
  point the build at a copy, or the comparison is noise.
- `--keep` saves each mismatching request as an input for `app record`, so a difference seen
  live is replayed with the full diff from then on.

## One system, not two modes

Shopify chose to go all in on Rust, so it would manage one system rather than two modes side by
side. A flag that keeps both forever doubles every fix, every test and every incident. The kill
switch is for the rollout, not for good: `app lift` removes the fallback once nothing falls back
and every unit passes `gate`, and a unit bridged with `--end-state replace` has its original
deleted after cut-over.

## Ways a defect ships, and what stops it

Shopify's post lists eight ways a defect ships and the instrument that stops each one. This is
the same exercise for a port made with Rattle Anything. Each row names the check that stops it; the
last rows are what Rattle Anything does not stop.

| How a defect ships | What stops it |
| --- | --- |
| The port differs on an input that was recorded | `diff`, and `gate`'s `behavior` check; `app replay` for a whole app |
| The port differs on an input nobody recorded | `gate`'s `held-out` check, `fuzz --keep`, `record --from-tests`, real inputs with `record --inputs` |
| The port has the wrong threshold (`>` for `>=`) | `record` and `gate`'s `held-out` check, which try the values around each constant of the source and the port (TypeScript/JavaScript and Python) |
| The original reads the clock or random numbers | `held-out` and `fuzz` report inputs it answers differently on two runs; record with `--pin-clock` |
| A recorded answer is not what the original gives | `held-out` asks every recorded input again on each run (50 of them when the original is too slow, and it says so) |
| A faster version of a port that passed changes an answer | `equiv` compares it with the port you keep or with a commit; `gate` still compares it with the original |
| An agent accepts its own differences | The MCP server refuses `force`, `accept_*` and `dumped`. Keep `--allow-loosening` off for agents that work without someone watching; when one reports `owner_decision_required`, read what the flag covers and run it yourself if you agree |
| A difference only production traffic shows | `shadow` with its journal and `fuzz --journal --keep`, `app shadow --keep`, and front door fallback journals read by `obligations fallbacks` |
| A wrong error type, or an error path the port never reaches | `diff` compares the error class (`record --messages` adds the message); `gate`'s `error cases` and `panics` checks. An error path no recorded call reached is a warning with its file and line, and is named in the answer |
| A forgotten side effect: a webhook, an email, a database row | `app record --effects` and `--db-dump`, compared by `app replay`. For a single unit, `gate` names the direct file, network and process calls of TypeScript, JavaScript and Python (`side effects`, a warning) and compares none of them |
| The port answers from the recording instead of computing | `gate`'s `literals`, `runtime` and `spawns` checks, and for TypeScript/JavaScript napi and Python PyO3 ports `held-out`, whose answers stay in memory while the port runs. In every language `canary` replays changed answers, for functions that return plain text, a number or a boolean. A port in another language that opens `cases.jsonl` on disk gets only a `runtime` warning |
| The checks were weakened: cases edited, tests deleted, differences accepted, failures listed | `gate`'s `recording`, `tests`, `tests baseline`, `known diffs`, `accepted diffs` and `known failures` checks; with no tests baseline (fresh clone or CI), every `known-failures.txt` entry is treated as new and needs explicit `--accept-known-failures <N>` acceptance; a case field nothing reads is refused, so a misspelled check is never skipped. In CI, `gate --base <ref>` compares with a commit, so deleted tests and a smaller recording fail there too |
| A check itself stopped catching what it should | `selftest` plants wrong ports and expects each to be refused |
| The original changed after it was recorded | Its source: `gate`'s `recording` check and `map --check`. Its answers, also after a package or runtime update: `drift` and `gate`'s `held-out` check, on the recorded inputs. `app drift` for a whole app |
| A correction the user made is lost in the next unit | `rules`: every later prompt carries `rust/RULES.md` |
| Something the original offers that no case exercises (an export, a flag, a route, an environment variable) | `gate`'s `coverage` check for exports; `obligations --check`, which `app lift` also runs |
| The port is slower as its callers call it | `bench`, bridge included, and `gate`'s `budgets` check against the budgets in `gate-settings.json` |
| A move that cannot be undone | `RATTLE_ANYTHING_UNIT_<NAME>=original`, `disable`, `log`: the code only, not the data |
| After a rollback, the original cannot read what the port wrote | `app handoff`, for a CLI and the values its recorded cases write. Otherwise not checked: try both directions by hand before a command that writes goes live ([Data a rollback does not cover](#data-a-rollback-does-not-cover)) |
| A hand-written version of a routine the original took from its standard library (Ruby sees no extension in `..png`) | `gate`'s `stdlib copies` check names the copy and the inputs where it usually differs (a note, or a failure with `"block_stdlib_copies": true`); a case with that input, added with `--inputs`, proves it |
| Load, concurrency, memory and failure behavior | Not compared. Load tests, fault injection and a failover rehearsal ([Behavior beyond output](porting-guide.md#behavior-beyond-output)) |
