---
title: Coverage
description: How to inspect recorded input variety, source lines reached during recording, and the gate check for untested exports.
---

# Coverage

A passing `diff` can include differences you approved in `known-diffs.jsonl`. Check those exceptions alongside the matches. Use `coverage` to see which inputs the recording exercised and where to add cases.

## Inspect recorded inputs

The `coverage` command inspects the inputs already in a unit's recording. It reports input shapes, duplicates, class calls and error counts without running the port or measuring source lines.

After completing the [first-port recording walkthrough](https://github.com/Bigchaka02/rattle-anything/blob/main/docs/examples/first-port.md), run the following command.

```sh
rattle-anything coverage rust/check-rs
```

This helps you see what kinds of calls the recording contains. Choose numeric domains from the behavior you need to preserve.

### Inspect numeric gaps

For a numeric example, use the `sampleCurve` recording from [Thomas O’Neill](https://github.com/oneilltomhq)’s [three-rs](https://github.com/oneilltomhq/three-rs). Follow the [verification setup](https://github.com/Bigchaka02/rattle-anything/blob/main/docs/examples/three-rs/README.md#reproduce). The verification guide runs:

```sh
rattle-anything coverage "$VERIFY_DIR/bridge" \
  --interval sampleCurve:0:0:1 --interval sampleCurve:1:0:1 --interval sampleCurve:3:0:1
```

Each `--interval` is `FUNCTION:INDEX:LOWER:UPPER`. The index is the zero-based position of the recorded argument: `0` is the first argument, `1` the second, and so on. The lower and upper numbers define the finite range to inspect; here, `0` and `1` are the bounds. The report distinguishes endpoint values from strict interior values and values outside the range. The selected positions follow the [verification guide's explanation and example](https://github.com/Bigchaka02/rattle-anything/blob/main/docs/verification-confidence.md#find-a-gap-in-recorded-inputs).

In that example, only 33 of the original 449 curve calls used a time strictly inside (0, 1), and only five of those also had both x coordinates in [0, 1]. Adding 504 probes raised those counts to 953, 537 and 509, respectively, but the top quarter of the first x coordinate still had no interior sample. A useful next input is a call with that coordinate set to `0.9` and an interior time such as `0.5`. Keep the earlier recording so you can compare what the new input adds.

Input variety, source-line coverage and the gate's export check answer different questions:

- **Input variety** describes the recorded calls: which argument shapes and numeric regions appeared, including duplicates, class calls and errors. A gap suggests a useful next input; it does not prove a code path was missed.
- **Source-line coverage** measures which lines of the original ran during recording. `record` measures lines for TypeScript/JavaScript using V8 coverage, and for Python using `sys.monitoring` on 3.12 and later (`sys.settrace` before). Other languages do not measure it yet. `gate` prints the reached-line share and files with the most lines missed as information only. It never fails gate on line coverage alone.
- **The gate's export check** fails when an export of the unit has no recorded case and is not waived. Its `fix` gives the two ways out: record a case for each export it lists (`record --inputs`), or, for one that needs no case, run `rattle-anything obligations waive <id> --reason "<why>"` from the repository.

On Fuse.js, the cases ran 81% of the lines the unit imports ([status](/docs/project/status)).

## Raising it

Lines the cases never reach are behavior nobody checked. Reach them with:

- `record --from-tests -- <test command>`, to record every call the original's own test suite makes;
- `record --inputs`, with real inputs that take the paths the generated ones miss (structured arguments, domain strings).

See [Record](/docs/concepts/record) and [What it can't catch](/docs/concepts/limits).
