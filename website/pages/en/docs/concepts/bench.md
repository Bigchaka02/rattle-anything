---
title: Bench
description: bench times the recorded cases on the original and on the Rust, bridge included, and gives a verdict. Rust is not always faster.
---

# Bench

```sh
rattle-anything bench <crate>
```

`bench` times the recorded cases on the original and on the built Rust module, bridge included, and returns the rows and a verdict with advice: ship, keep the slower functions in the source language, or port a bigger unit. When the port is slower, `bench` prints it as "N.Nx slower" (the speedup turned round), in each row and in the overall line, never as a number below 1; `--json` gives the raw ratio in `speedup`, below 1 when the port is slower. `--min-ms` sets the minimum measured time per function and side (default 200).

Follow the verdict. Do not ship a port that makes callers slower without saying so.

`bench` saves its rows in `.rattle-anything/last-bench.json`, stamped with the port version. A budget in the crate's `gate-settings.json` (`{"budgets": {"slugify": {"max_times_original": 1.5}}}`) then makes `gate` fail when the port is slower than allowed. See [Gate](/docs/concepts/gate#budgets).

## Compare two runs

Save each run before and after changing the port. Use the same machine and recording.

```sh
rattle-anything bench <crate> --json > before.json
# Change and rebuild the port, then repeat the measurement.
rattle-anything bench <crate> --json > after.json
rattle-anything bench --compare before.json after.json
```

If Rust went from 80 to 100 ns per call, the change is +25%. The original
could have slowed from 160 to 200 ns at the same time. Both runs would say
2x faster, hiding the change in Rust time.

The CLI reads only the two files. It joins functions by name and shows both
timings in each run. Added, removed and failing functions, zero or changed
case counts and unusable Rust timings get a status instead of a percentage.
A null timing or speedup from a non-finite measurement marks only that row
as `invalid_time`. Missing fields still fail the comparison.
Equal counts alone cannot establish that the inputs were identical. The
comparison sets no pass threshold and does not update the saved gate budget.

Add `--json` for the rows in function name order. Each has `fn`, `status` and
the `before` and `after` rows (null for a missing side). Only compared rows
have `change_pct`. Use ordinary bench reports, not `--baseline` results.

## Find a batch size

For a trusted JS/TS N-API port with a [generated batch](/docs/concepts/batches),
measure how many items it takes to beat a loop over the original. For example,
if you built a batch for `score:text`, run the following in the crate directory.

```sh
rattle-anything bench --batch-sweep score
rattle-anything bench --batch-sweep score --batch-sizes 1,2,5,10,20 --json
```

The report names the JavaScript baseline in `original_file`. The sweep imports
that source file from the bridge manifest. If you recorded a compiled entry
point with `record --module`, verify that the reported file is the one you
want to time.

The sweep needs a current build and a fingerprinted recording. It uses all calls
to the selected function in recorded order. Only the batch parameter can vary.
Supply every argument, use numbers, booleans or strings, and keep only successful
calls without side effects. If `score(text, query)` varies both parameters, create
a separate benchmark fixture with a fixed query. For example, use
`record --count 0 --inputs calls.jsonl` in a **separate test crate** to avoid
overwriting the main verification recording.

- The default sizes follow 1, 2, 5, 10, 20, 50 and so on, ending with the full recording.
  You can request up to 16 distinct sizes within the case count. Every pass includes
  the final partial batch. The `tail` column gives its length, or zero for an exact fit.
- Both paths check each result against the recording with `Object.is`, including
  during timing. For a Rust `bool` result, the sweep reads the N-API batch bytes
  `0` and `1` as `false` and `true`. Any other byte or a mismatch stops the sweep.
  Each Rust chunk pays for input packing,
  constructing the batch and reading the results. An index reused across queries
  needs its own benchmark.
- Five paired trials alternate which path runs first. `--min-ms` sets total measured
  time per side and size, split across those trials. The two timing columns are
  medians in nanoseconds per item. Speedup is the median of the five paired ratios.
- A recommendation requires at least four wins and a median speedup of at least
  1.05× at that size and every larger tested size. This heuristic applies only to
  the tested inputs, sizes and machine. `recommended_size` is `null` when none qualify.

The MCP `bench` tool accepts `batch_sweep` and `batch_sizes`. This experiment leaves
the saved scalar timings and activation decision unchanged. The
[batching example](/verify#three-rs) uses math from [Thomas O’Neill](https://github.com/oneilltomhq)’s [three-rs](https://github.com/oneilltomhq/three-rs) in a custom five-parameter batch with the same timing algorithm.

## Why a port can be slower

A port called once per item pays the bridge once per item. What decides it:

- **Interpreted originals (Python, Ruby)**: the call into Rust costs about 100-300 ns and the Rust code is much faster than the interpreter, so even small functions win.
- **Compiled originals (Go, Java after the JIT)**: the original leaf function takes 4-90 ns; one cgo call alone costs about 80 ns, a JNI call with strings more. These languages gain only when one call does a lot of work: port a function together with its callers.
- **C**: there is no crossing; the Rust code is compared with the C code directly.

Measured per call on real code ([six languages](/docs/real-world/six-languages)):

| Language | Rust vs the original (`bench`, geometric mean) | Verdict |
| --- | --- | --- |
| Ruby | **4.4x faster** (3.6-7x per function) | ship |
| Python | **1.35x faster** (1.5-1.9x on most calls) | ship |
| C | 1.1x slower: ctype 1.1-1.4x faster, glibc's tuned `strtod`, `strspn`, `strcmp` 1.4-2.0x slower | optimize or keep the slower ones |
| Java | 5.6x slower | port bigger units |
| Go | about 25x slower | port bigger units |

All 29 functions of x18n's core that can move without an API change were ported: every gate passes and 7,925 recorded cases match exactly, and `bench` showed the ports are slower than the TS as called from JS, because the bridge costs more than the work ([report](https://github.com/Bigchaka02/rattle-anything/blob/main/demo/x18n-core/README.md)). The Rust port of vercel/ms ran at 1.8x slower per call over its recorded cases ([case study](/docs/real-world/vercel-ms)).

## What wins: moving the loop

`profile` finds the loop around a hot function, and `--batch` moves the whole loop into Rust, on all cores. See [Batches and hot paths](/docs/concepts/batches).

::: tip Measure on a quiet machine
Run `bench` on a quiet machine, run it twice, and name the hardware and core count next to every published number.
:::
