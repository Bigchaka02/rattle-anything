# What counts as a recorded class scenario?

For [issue #2392](https://github.com/erkamyaman/rust-anything/issues/2392), we screened the
[86 changes from 3217e0c9 to 0c1615d2](https://github.com/mattzcarey/everystate/compare/3217e0c9e1c12f4d2deca636c65895d94414af91...0c1615d23ef4d06f22cc1e0671bcbbb9de8a6bfa)
and followed the graph identity and step cache fixes into Rust Anything's class explorer.

## What changed

[Graph identity](https://github.com/mattzcarey/everystate/pull/185) and
[step cache keys](https://github.com/mattzcarey/everystate/pull/204) both raised the same
question. When can two observations stand in for each other? Everystate found two ways
of writing the same TLA+ value could split a graph. We found different Python calls
could collapse into one coverage entry.

- Python can branch on `type(x)` or the first key in a dictionary. The explorer already
  distinguished those inputs when it read back a batch. The final summary sorted keys
  and treated `1` and `1.0` as interchangeable. A recording of `Cache(1.0).get("a")`
  could cover a missing `Cache(1).get("a")`. Both steps now use the same Python input
  key, including constructor and method arguments. JavaScript retains its number
  normalization because its recorder writes `1.0` as `1`.
- A recording can list `get("a")` even if the constructor threw before the first call.
  The summary checks the result of each scheduled step with the recording validator.
  A constructor exception still counts for a constructor-only scenario. A method
  exception counts as an observed result when that method ran.

The change affects the missing-scenario count reported at record time. Existing recordings
keep their saved summaries until recorded again. This count describes which sequences ran.
The separate diff still determines whether the Rust port reproduced their outcomes.

## Scope

- [Projected graphs](https://github.com/mattzcarey/everystate/pull/156) group states for
  display. The explorer retains full state identities so a projection cannot remove a
  distinguishing sequence. Its DOT output already groups edges by source and target IDs.
- [Action IDs](https://github.com/mattzcarey/everystate/pull/211),
  [worker-local strings](https://github.com/mattzcarey/everystate/pull/229) and
  [large fingerprint sets](https://github.com/mattzcarey/everystate/pull/231)
  address different limits. Rust Anything assigns calls by vector position, keeps
  the state index local to one search and caps exploration at 30,000 runs per class.
- TLC parser and evaluator rules, temporal checks, the TLA+ suite runner, WebAssembly
  builds and packaging stay upstream. Rust Anything runs the original class in its own
  language. We added no dependency or new command.

## Reproduce

```sh
cargo test --locked --lib explore::tests::summary_
cargo test --locked --test explore
```

The unit tests change only the recorded input type, dictionary order, or step results
while keeping the planned calls fixed. They check both missing and matching cases.
