# Two TypeScript functions in Rattle

`src/work.ts` has an edit distance and a prime counter. [`rust/work-rs/src/port.rt`](rust/work-rs/src/port.rt) is their port. Rattle compiles it with its optimizer, and `gate` passes: 17 recorded calls and 163 new inputs.

```sh
export RATTLE_HOME=/path/to/rattle/rattle   # with a compiler: docs/rattle-compiler.md
rattle-anything build rust/work-rs
rattle-anything gate rust/work-rs
rattle-anything bench rust/work-rs
```

How much faster than the TypeScript, bridge included, in three runs:

| Function | Rattle, `O3` | rustc |
| --- | --- | --- |
| `distance` | 5.1, 5.2, 5.2 | 4.1, 3.9, 4.0 |
| `primes` | 4.4, 5.3, 5.1 | 5.3, 4.2, 4.7 |

27 December 2026, on a cloud machine with four cores of an Intel Xeon at 2.1 GHz, Linux and Node 22.24.0.

`gate` refused the port three times first. It ended the process on a new input, then on `primes(-1)`, and it was wrong for `primes(1.9999999999999998)`.
