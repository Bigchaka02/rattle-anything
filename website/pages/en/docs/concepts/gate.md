---
title: Gate
description: gate is the definition of done for a port. Every check it runs, and how to fix a failing one.
---

# Gate

```sh
rattle-anything gate <crate>
```

Done means `gate` passes. It checks:

- `cargo fmt`, clippy with `-D warnings`, and cargo tests;
- `unsafe` only with `// SAFETY:` comments, and nothing `unimplemented!`;
- `anneal`: for a crate that keeps `unsafe`, what [Anneal](#anneal) proved about it, a warning unless `gate-settings.json` sets `"anneal": "require"`;
- a recorded failing case for every place the original fails on purpose (`throw`, `raise`, an `error` result). Add one with `record --inputs` when gate names it;
- `error cases`: a warning for each error path of the original that no recorded call reached, with its file and line and an input to start from (TS/JS and Python);
- `side effects`: a warning that names the original's direct calls that change a file, use the network or start a program (TS/JS and Python). A port that skips one still passes, so check it by hand;
- `function results`: only the name of a returned function is recorded. Inside a returned object that is a warning; when the whole result is a function, the gate fails;
- no `unwrap`, `expect` or `panic!` in a function whose original returns an error. Return `Err`; for a state the original also treats as impossible, a `// INFALLIBLE: <why>` comment;
- the port at most 3x the original's lines (plus 50 lines for imports and signatures), unless the user allowed the unit more with a `[[size]]` decision and its ADR;
- the module builds, and every export is present;
- recorded cases match under the active comparison rules, accounting for [known diffs](/docs/concepts/diff#known-diffs) and [known failures](#known-failures-and-progress). The recording must be [current](/docs/concepts/diff#stale-recordings).
- `batch`: a custom `<Fn>Index` in `port.rt` must match the recorded cases through its `run` and `rank` ([batches](/docs/concepts/batches)), so a gate can fail with every case matching;
- `canary`: recorded calls replayed with a changed answer, which the port must not match. It catches a port that returns what the replay expects instead of computing it;
- `held-out`: fresh inputs from a new seed, inputs around the constants in the source, and recorded ones with one change, must match the original (TS/JS napi and Python PyO3 ports; `--held-out-cases 0` turns it off);
- `literals`: no recorded values hard-coded in the port;
- `spawns` and `runtime`: the port does not run the original, start another program, or read the recording;
- `trust changes`: with `--base <ref>`, what this checkout changed in the files that decide what the gate checks, with a SHA-256 of the list. Only the owner accepts it, with `--accept-trust-changes <sha256>`;
- `tests`: no tests or assertions removed since the last passing gate. If `.rattle-anything/tests.json` is gone although the last gate in that folder passed, `tests baseline` fails; `--accept-missing-baseline "<reason>"` passes it and writes the reason into the verdict and the audit log;
- `known failures`: a case listed in `known-failures.txt` that now passes, or entries added since the last passing gate (until `--accept-known-failures N`). With no tests baseline, as on a fresh clone or in CI, every listed entry counts as new and the check fails closed until explicitly accepted;
- `budgets`: the performance budgets in `gate-settings.json`, checked against the last `bench` of the same port version;
- `stdlib copies`: hand-written copies of standard-library routines the original calls, listed as notes, or failing with `"block_stdlib_copies": true` in `gate-settings.json`;
- a recorded case for every export, or a waiver ([coverage](/docs/concepts/coverage)); the line count next to it is information only. For TS/JS and Python the line also names conditions of the original that [no recorded input reached](/docs/concepts/record#what-no-input-reached). A waiver holds for the code it was made on: when the function changes, the item opens again;
- `lifted`: after [`app lift`](/docs/whole-apps/lift) the unit has no bindings, so `build`, `api` and `behavior` do not run and gate lists what it ran instead. `app replay` checks the behavior. The check fails while `rust/app` can still hand cases to the original;
- `lockfile` and `advisories` (warnings only): reported in gate output without failing the gate.

Each failed check carries a `fix`: run that first. An option that would loosen a check is never in `fix`. It is listed separately as "only the owner decides".

## Read the answer

A gate can pass with checks that did not run, so it ends with what is known:

```
Matches the original on everything tried. Not shown by these tests: 1 error path (levy at src/ledger.ts:5).
  tested    200 recorded calls, 150 new inputs
  unknown   1 error path (levy at src/ledger.ts:5): no recorded call reached it
  unknown   bench budgets for 1 function: not timed
  rests on  float tolerance 1e-9
This is a test result, not a proof. Other inputs may differ.
```

The first line names up to three things the tests did not show. Read them before you switch a port on.

`gate --json` has the same in `answer`, `say` and `claims`. Each claim names its level: `tested` means compared on particular inputs, `unknown` means it did not run. `--summary-file FILE` appends the answer as Markdown, for example to `$GITHUB_STEP_SUMMARY`; the file must be outside the crate.

## Compare with the base branch in CI

A fresh clone has no earlier gate to compare with, so a branch could delete tests or record fewer cases unnoticed. Give gate the commit the branch starts from:

```sh
rattle-anything gate ./port --base origin/main
```

Each change that makes the gate easier to pass, or changes what it compares with, fails the `trust changes` check until the owner accepts that exact list. Keep the accepted digest in a repository variable, where a branch cannot edit it.

## Publish check results in CI

Keep the gate exit status so a failed check still fails the job. Configure
your CI runner to collect `gate.xml` as a JUnit report even on failure.

```sh
status=0
rattle-anything gate ./port --json > gate.json || status=$?
rattle-anything gate --junit-from gate.json > gate.xml || exit 1
exit "$status"
```

Each check becomes one test case. Only the check name and verdict appear
in the XML. Details and suggested fixes can contain recorded inputs, so keep
the JSON private. The converter reads the saved file without loading the port.
It succeeds for a valid report even if checks failed. A missing, malformed
or inconsistent report fails conversion before any XML is written.

Use a single report of at most 8 MiB. You can also convert the saved
`./port/.rattle-anything/last-gate.json`. That file describes the last run.
It does not establish whether the port has changed since then.

## Reviewing known differences

Review each new or replaced `known-diffs.jsonl` entry. A replacement requires review even when the count stays the same. If the previous baseline only recorded a count, review the entries once after upgrading. Use the exact `--accept-known-diffs N` printed by `gate` only after approving the changes.

## Known failures and progress

`known-failures.txt` lists the recorded cases the port does not match yet ([Diff](/docs/concepts/diff#known-failures)). A listed case that fails does not fail `behavior`, whose line says how many known failures it set aside. Entries added since the last passing gate fail until accepted with `--accept-known-failures N`. If `.rattle-anything/tests.json` is absent, as on a fresh clone or in CI, there is no trusted comparison: every listed entry is treated as new, so the `known failures` check fails and prints the exact acceptance count. Review the list before using that flag; for example, five intentional entries require `--accept-known-failures 5`. A listed case that now passes still fails the check until its line is removed. Every gate prints `progress`, passing, known-failing and failing cases of the total, and appends it with the time and the commit to `.rattle-anything/progress.jsonl` (the last 100 runs):

```sh
rattle-anything gate <crate> --history          # the counts of the last runs, without running the gate
```

## Budgets

`gate-settings.json` in the crate sets how slow the port may be. Each budget names a function or class, and `*` covers functions and classes without a named budget:

```json
{ "budgets": { "slugify": { "max_times_original": 1.5, "max_ms": 0.05 }, "*": { "max_times_original": 2 } } }
```

Class budgets use the class name. Gate reports a class budget as untimed if the saved bench has no row for that class. `max_times_original` is the port's time over the original's and `max_ms` the port's time per call in milliseconds, both with the bridge included. `bench` saves its rows in `.rattle-anything/last-bench.json`, and `gate` checks the budgets against them when they were timed on the same port version. Gate never runs `bench` itself: without a current run it says the budgets were not checked. A misspelled field or a budget for a function or class the unit does not port fails the check.

## Standard-library copies

A port that splits a file name on the last `.` by hand usually differs from the original's `path.extname` or `File.extname` on `..png` or `.bashrc`. When the original calls such a routine (file extension or basename, path joining, whitespace trimming, case-insensitive compare, URL encoding, integer parsing with a radix) and the port has a hand-written version, `gate` names the port's file and line, the original's call and the inputs where they usually part. Add those inputs with `record --inputs`, or use a crate that does the same as the original's routine. `"block_stdlib_copies": true` in `gate-settings.json` makes the findings fail the gate.

## Anneal

Gate checks that a port matches the original program. [Anneal](https://github.com/google/anneal) proves Rust code against a spec written in Lean 4, for example that an `unsafe` block is free of undefined behavior for every input the spec allows. A port that keeps `unsafe` for speed or FFI can have both.

When a crate has `unsafe` (with its `// SAFETY:` comments), `cargo anneal` is installed, the machine is x86-64 Linux, and the crate has `anneal/request.json` with its `Spec.lean` and `Proof.lean`, gate runs:

```sh
cargo anneal verify --request anneal/request.json --receipt-out .rattle-anything/anneal-receipt.json
```

and prints its result on an `anneal` line after `unsafe`:

```text
pass  unsafe      1 unsafe use, with a `// SAFETY:` comment
pass  anneal      warning: not supported for this code: port::double: body mixes reference and raw-pointer locals, ...
```

The line says `verified`, `not supported for this code` (Anneal refused a construct, listed with its function), `failed` with the first errors, or `could not run`. Anneal is alpha: it verifies a scalar subset of Rust today, with an experimental profile for slices and raw pointers, and runs on x86-64 Linux only. So the line is a warning and never fails the gate, unless the crate's `gate-settings.json` says so:

```json
{ "anneal": "require" }
```

Then anything but `verified` fails `anneal`, and so does a missing Anneal or `anneal/request.json`. `"anneal": "off"` hides the line and the note. Without Anneal, gate adds a note that suggests it. Anneal runs under the same time limit as cargo (`RATTLE_ANYTHING_COMMAND_TIMEOUT` raises it). `RATTLE_ANYTHING_ANNEAL` names a program to run in place of `cargo-anneal`, for example a script that runs it in a Linux container from macOS; gate then skips its platform check.

Start the proof files with `cargo anneal init --proof-dir anneal` in the crate, and see `cargo anneal skill --example` for a whole `request.json`. The `--manifest-path` form of `cargo anneal verify` refuses a crate with dependencies, a `[profile]` or a `[lints]` table, which bridged crates usually have, so the request names the port's own files.

## Then report, and wait

When the gate passes, the workflow skill has the agent report what changed (files, functions, bridge, batches), the gate output, diff counts and bench numbers, behavior differences or risks left, and what is left in the plan, and wait for the go-ahead before the next unit.
