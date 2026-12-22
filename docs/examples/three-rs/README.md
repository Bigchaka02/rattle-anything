# Three-rs on Apple M4

[Thomas O’Neill](https://github.com/oneilltomhq) created [three-rs](https://github.com/oneilltomhq/three-rs), a Rust port of [Three.js](https://github.com/mrdoob/three.js). We built on his renderer, examples and image tests. [Our upstream contribution](https://github.com/oneilltomhq/three-rs/pull/367) includes the Metal work, additional scenes and optional Rattle Anything checks. The [independent checkout](https://github.com/erkamyaman/three-rs) has its own dependency history.

## A wrong curve that passed every recorded call

Two animation curves can start and end at the same positions and take different paths in between. To check our recording, we deliberately returned the input time for coincident handles inside a segment. The first 4,308 calls all matched. Just 33 of the 449 curve inputs were inside the segment, and none triggered that branch.

We added 63 interior times for each of eight shapes. At time `0.015625` with handles `[0, 1, 0, 1]`, Three.js returned `0.5781250002259539`. The shortcut returned `0.015625`.

| Implementation | Mismatches in the expanded 4,812 calls |
| --- | ---: |
| Always interpolate linearly | 542 |
| Swap time and value coordinates | 466 |
| Linearize coincident handles | 63 |
| Original Rust implementation | 0 |

These are deliberate changes in disposable builds. [Inspect the experiment](https://github.com/erkamyaman/three-rs-upstream/blob/288b223/docs/verification.md#a-green-result-that-missed-a-bug) and [check your own input coverage](../../verification-confidence.md#find-a-gap-in-recorded-inputs). The extra cases still left a gap in the upper quarter of the first control point’s x coordinate.

## What Rattle Anything checked

On 15 December 2026 we replayed three recordings against [the standalone wgpu 31 checkout](https://github.com/erkamyaman/three-rs/tree/c66660ca21546b09274d4a63e6b9351b8206b761) derived from [Thomas O’Neill’s three-rs](https://github.com/oneilltomhq/three-rs). We used Rattle Anything 6.1.0, Rust 1.100.0, Node 24.15.0 and Three.js [5f610f5](https://github.com/mrdoob/three.js/tree/5f610f516730eb11e0166d9fc21dfc34538dcdeb) on macOS arm64.

| Adapter | Matched calls | Recording | Replay |
| --- | ---: | --- | --- |
| Math and Bézier interpolation, 15 functions | 4,812 / 4,812 | [JS](evidence/math-original.json) | [Rust](evidence/math-rust.json) |
| State, geometry, textures and other native probes, 16 functions | 6,383 / 6,383 | [JS](evidence/native-original.json) | [Rust](evidence/native-rust.json) |
| Shadow cascade splits, rounded to nine decimal places | 181 / 181 | [JS](evidence/shadows-original.json) | [Rust](evidence/shadows-rust.json) |

Each pair has the same recording digest. These totals include generated and repeated inputs. The adapters called selected functions in the full crate. Only four isolated math modules ran through the [additional gate checks](evidence/math-gate-summary.json), including 383 fresh and 592 perturbed inputs.

To repeat this run, use a fresh checkout of the linked standalone revision. Set `THREE_JS_DIR` to the pinned Three.js Git checkout and put Rattle Anything 6.1.0, Cargo, rustfmt, Clippy and Node on your path. Run from the standalone root.

```sh
sh tools/verify/run.sh
sh tools/verify/native/run.sh
bash tools/verify/cascades.sh
```

Each command prints its evidence directory. Compare `sha256` between the two reports from that run and check `passed`, `matched` and `missing`. A different generator or runtime can produce a different recording. The binding timing experiments use an earlier revision.

## Four workloads on Apple M4

On 16 December we ran a separate experiment with [Thomas’s project](https://github.com/oneilltomhq/three-rs) at [faa26286](https://github.com/oneilltomhq/three-rs/pull/382). [Erkam Yaman](https://github.com/erkamyaman) used Rattle Anything 6.1.0 to record deterministic outputs from Node and replay them against native Rust. The [replay report](https://github.com/erkamyaman/three-rs-upstream/blob/46780c9e50f4a1fbd66427e8df9e907deef38d9a/docs/m4/stress/validation/rust/app-cases/replay-report.md) shows four matches and zero skips.

| Case | Output checked |
| --- | --- |
| Scene graph | Visible count and visibility hash for 50,000 leaves at each of 100 steps |
| Cloth | Hash of 16,384 particle positions at each of 100 steps |
| Generated terrain | Count and hash of 4,320,000 position, normal and UV values |
| Cerberus OBJ | Count and hash of 804,984 values from the same attributes |

The first cloth trial diverged at step 64. Both implementations now round the driving inputs for wind and sphere motion to Float32 before each step. The adapter compares 32-bit fingerprints of the resulting Float32 coordinates. Rounding can hide smaller differences and hashes can collide.

Timing was separate. On this M4, median cloth solver time was **2.31 ms in Node and 1.13 ms in Rust**. Parsing the terrain from memory took **162.39 ms in Node and 83.19 ms in Rust**. Neither measurement includes drawing. See the [paired measurements](evidence/m4.json), [benchmark PR](https://github.com/oneilltomhq/three-rs/pull/383) and [reproduction instructions](https://github.com/erkamyaman/three-rs-upstream/tree/46780c9e50f4a1fbd66427e8df9e907deef38d9a/docs/m4#reproduce).

## What about the renderer?

In [the Phong lighting fix](https://github.com/oneilltomhq/three-rs/pull/382), the original Rust scene passed frame zero and failed the next 191 frames. Restoring the half-speed orbit brought all 192 frames within tolerance. The [per-frame counts](evidence/lights.json) use Three.js’s comparator at threshold 0.1 on 400 × 250 images. Fewer than 100 flagged pixels passes. The GIF in the main README samples this replay at eight frames per second.

<p align="center">
  <a href="https://github.com/erkamyaman/three-rs/blob/c66660ca21546b09274d4a63e6b9351b8206b761/examples/webgpu_ocean.rs"><img src="https://raw.githubusercontent.com/erkamyaman/three-rs/c66660ca21546b09274d4a63e6b9351b8206b761/docs/gallery/webgpu_ocean.jpg" width="32%" alt="Sunset over the ocean"></a>
  <a href="https://github.com/erkamyaman/three-rs/blob/c66660ca21546b09274d4a63e6b9351b8206b761/examples/webgpu_tsl_vfx_tornado.rs"><img src="https://raw.githubusercontent.com/erkamyaman/three-rs/c66660ca21546b09274d4a63e6b9351b8206b761/docs/gallery/webgpu_tsl_vfx_tornado.jpg" width="32%" alt="Glowing particle tornado"></a>
  <a href="https://github.com/erkamyaman/three-rs/blob/c66660ca21546b09274d4a63e6b9351b8206b761/examples/webgpu_compute_particles_snow.rs"><img src="https://raw.githubusercontent.com/erkamyaman/three-rs/c66660ca21546b09274d4a63e6b9351b8206b761/docs/gallery/webgpu_compute_particles_snow.jpg" width="32%" alt="Snow falling around a pine tree"></a>
</p>

*Frames from the Three-rs gallery. Select one to see the Rust code. The renderer has [separate visual tests](#what-about-the-renderer).*

We used Rattle Anything for recorded calls. Thomas’s image tests use Three.js’s pixel comparator. A single matching frame can miss animation drift. In the fire scene, the first frame matched, but 1,384 of 100,000 pixels differed at step 119 with fixed 34 ms steps.

The [contribution at 288b223](https://github.com/erkamyaman/three-rs-upstream/tree/288b223) has Rust examples for all 215 eligible WebGPU pages from the pinned revision. Another 16 pages require different checks. Of the 215, **155** have default image checks, **56** are opt-in and **4** have no image test. This inventory leaves APIs, user interactions and other platforms to verify.

| Default image suite on the wgpu 30 contribution | Matched |
| --- | ---: |
| Chrome 159 with SwiftShader | 155 / 155 |
| Apple M4 with Metal | 152 / 155 |

The same three scenes missed the reference JPEGs in the original JavaScript on that Mac. Comparing Rust directly with JavaScript found zero pixels above Three’s threshold for those scenes. Smaller differences remain. [Inspect the comparison](https://github.com/erkamyaman/three-rs-upstream/blob/288b223/docs/metal.md) · [Review the page inventory](https://github.com/erkamyaman/three-rs-upstream/blob/288b223/docs/parity.md#pages)

## What changed performance?

**A single call per curve lost time at the Node boundary.** On the same 600 curves, sending one packed array to Rust delivered 1.34× the throughput of JavaScript. This was a prototype using the isolated math modules. The renderer measurements below cover Rust alone.

Measured 13 December 2026 on Apple M4, 16 GiB, macOS 27.3 arm64, Rust 1.100.0 and Node 24.22.3. [Three-rs at `6b2b965`](https://github.com/erkamyaman/three-rs/tree/6b2b96501e5bd5c6db78f831cb86102bdad4530c) and [Three.js at `5f610f5`](https://github.com/mrdoob/three.js/tree/5f610f516730eb11e0166d9fc21dfc34538dcdeb) supplied the implementations. Rattle Anything was built from the 5.3.1 development tree. The tables give the median of five trial means on a shared machine. Ranges show the smallest and largest trial means. Lower is faster. See [all five runs](trials.csv).

## Does batching help?

The harness selected all 600 recorded `sampleCurve` calls with `t` in [0, 1], including the endpoints and duplicate inputs. Each implementation returned the recorded output on every input under `Object.is` before and after the timed loops. There were 537 strict interior calls. The generated bridge’s alternate path was disabled.

| Method | Median ns per curve | Range |
| --- | ---: | ---: |
| Three.js | 107.64 | 106.49–108.49 |
| Generated Node bridge, one call per curve | 148.26 | 147.99–148.49 |
| Direct numeric N-API export, one call per curve | 163.39 | 162.99–163.89 |
| Custom N-API export, one call per 600 curves | 80.28 | 79.69–81.57 |

Each method warmed up for 1,500 operations, then ran 4,000 operations per trial in rotating order. Each operation used the same 600 JS rows. Timing includes allocation, packing five numbers per row for the batch path, serial evaluation and reading every result. The batch used a fresh `Float64Array` in each direction. This tests one batch size. It gives no crossover point for smaller workloads.

## At what size did batching pay off?

On the same M4, **50 curves per call** was the first tested size to qualify in
all three independent sweeps. Rust won 2 of 15 pairs at 20 and 14 of 15 at 50.
We did not test the sizes between them. A different workload or machine can move
that threshold.

| Curves per call | Run 1 | Run 2 | Run 3 | Faster pairs |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.20× | 0.24× | 0.20× | 0 / 15 |
| 2 | 0.33× | 0.34× | 0.32× | 0 / 15 |
| 5 | 0.60× | 0.58× | 0.59× | 0 / 15 |
| 10 | 0.75× | 0.79× | 0.75× | 0 / 15 |
| 20 | 0.96× | 0.92× | 0.97× | 2 / 15 |
| 50 | 1.27× | 1.14× | 1.11× | 14 / 15 |
| 100 | 1.18× | 1.16× | 1.17× | 15 / 15 |
| 200 | 1.20× | 1.21× | 1.21× | 15 / 15 |
| 300 | 1.22× | 1.23× | 1.22× | 15 / 15 |
| 600 | 1.24× | 1.23× | 1.22× | 15 / 15 |

Each column gives the median of five paired JS time / Rust time ratios. Every
trial uses the same 600 calls in order. Each size starts with warmup, then
alternates which side runs first. Each side runs for at least 300 ms total per
size. The timing includes packing and result validation with `Object.is` on
every pass. The earlier 1.34× measurement used a checksum during timing and
validated before and after. Those timings belong to separate experiments.

The archived timings use Git blob `8a7e03d65384af5ab809bb6211f17a68adb7e19b`
for `src/batch_sweep.mjs`. The current driver adds a check for unordered
or duplicate sizes when summarizing saved results. The timing loop is unchanged.

The [shared sweep driver](../../../src/batch_sweep.mjs) requires at least 4 of 5
wins and a median ratio of at least 1.05 at the selected size and each larger
tested size. The [raw runs](../../../website/content/three-rs-sweeps.json)
include all 150 timing pairs, runtime versions and input hashes. This example
varies all five parameters using a custom packed export. The CLI's
`bench --batch-sweep` uses a generated batch with one varying parameter.

## What does a scalar call cost?

`rattle-anything bench` used all 4,812 calls across 15 functions through a bridge linked to the full library. The 953 curve calls here include times outside [0, 1]. This workload differs from the controlled batch comparison. JavaScript was faster through all five trials for every function when the caller crossed into Rust once per value.

| Function | Inputs | JS ns/call | Node → Rust ns/call | Rust body estimate ns/call |
| --- | ---: | ---: | ---: | ---: |
| `clamp` | 430 | 12.72 | 51.65 | 0.67 |
| `euclideanModulo` | 338 | 13.96 | 59.51 | 5.14 |
| `mapLinear` | 445 | 16.09 | 59.64 | 0.02 |
| `inverseLerp` | 427 | 11.10 | 53.23 | 0.16 |
| `lerp` | 426 | 12.10 | 50.70 | 0.14 |
| `damp` | 435 | 15.40 | 63.45 | 1.88 |
| `pingpong` | 374 | 15.14 | 68.27 | 4.86 |
| `smoothstep` | 427 | 10.14 | 59.22 | 0.57 |
| `smootherstep` | 427 | 10.39 | 57.22 | 0.57 |
| `degToRad` | 25 | 8.02 | 41.77 | 0.13 |
| `radToDeg` | 25 | 7.93 | 40.77 | 0.13 |
| `isPowerOfTwo` | 30 | 12.01 | 39.29 | 0.17 |
| `ceilPowerOfTwo` | 25 | 14.38 | 48.18 | 2.95 |
| `floorPowerOfTwo` | 25 | 14.76 | 48.47 | 2.90 |
| `sampleCurve` | 953 | 101.07 | 126.44 | 49.86 |

The Rust body column subtracts a copy-only loop and floors the difference at zero. Fractions of a nanosecond are near the measurement floor. Use the actual caller timings for migration decisions. The benchmark calls the Rust bridge directly, with no routing through the original on failure.

## Renderer and instancing

The release viewer ran headless at 800 × 500, waiting for the GPU each frame. Each trial discarded 10 warm-up frames and averaged the next 60. The separate 131,072-instance benchmark used 1600 × 1000, warmed up three frames, then measured 50 frames still and 50 moving one instance. These are CPU-through-GPU-completion times on this machine. No browser renderer was timed.

| Scene or workload | Median ms/frame | Range |
| --- | ---: | ---: |
| `depth_texture` | 2.48 | 2.45–3.23 |
| `instance_mesh` | 1.81 | 1.79–3.64 |
| `lights_phong` | 0.92 | 0.61–0.94 |
| `shadowmap` | 1.97 | 1.83–3.02 |
| `layers` | 0.89 | 0.88–0.90 |
| 131,072 instances, still | 1.83 | 1.77–1.93 |
| 131,072 instances, one instance moving | 2.50 | 2.34–2.58 |

## Verification scope

The full library reproduced 4,812 of 4,812 recorded outputs through the adapter. Eight exports remained outside that boundary. Only the four isolated math modules passed the static gate and 975 further comparisons (383 fresh and 592 perturbed, seed 187). The same recording caught a deliberately wrong curve shortcut on 63 calls. These checks say nothing about renderer parity, production fallback frequency or the cost of an entire app.

## Reproduce

Use the two pinned checkouts above. To reproduce the recording, build Rattle Anything at [the development revision with `contract` support](https://github.com/Bigchaka02/rattle-anything/tree/478d7b0ee5d2e85c8895e4bfdd415bd41f547411). The published 5.3.1 package lacks this command. Run the [verification script](https://github.com/erkamyaman/three-rs/blob/6b2b96501e5bd5c6db78f831cb86102bdad4530c/tools/verify/run.sh) in the trusted Three-rs checkout. Use the printed evidence directory for `VERIFY_DIR`. Set `BENCH_DIR` to the folder containing [batch.mjs](batch.mjs) and [batch.Cargo.lock](batch.Cargo.lock).

```sh
cargo install --locked --git https://github.com/Bigchaka02/rattle-anything --rev 478d7b0ee5d2e85c8895e4bfdd415bd41f547411 --root "$PWD/target/ra-bench" rattle-anything
export PATH="$PWD/target/ra-bench/bin:$PATH"
export RATTLE_ANYTHING="$PWD/target/ra-bench/bin/rattle-anything"
export THREE_JS_DIR=/path/to/three.js
export BENCH_DIR=/path/to/benchmark-folder
sh tools/verify/run.sh
export VERIFY_DIR="$PWD/target/verify-XXXXXXXX"
cargo build --release --locked -p three-rs --bin viewer --bench instanced_mesh
for trial in 1 2 3 4 5
do
  for scene in depth_texture instance_mesh lights_phong shadowmap layers
  do
    target/release/viewer "$scene" --headless --frames 70
  done
  cargo bench --locked --bench instanced_mesh
  rattle-anything bench "$VERIFY_DIR/bridge" --json --min-ms 300 > "math-$trial.json"
done
node --expose-gc "$BENCH_DIR/batch.mjs" "$VERIFY_DIR" > timing.json
# Keep BENCH_DIR inside a full Rattle Anything checkout for the shared driver.
for run in 1 2 3
do
  node --expose-gc "$BENCH_DIR/sweep.mjs" "$VERIFY_DIR" > "sweep-$run.json"
done
```

The batch script builds an experimental addon in a temporary directory and checks all outputs before reporting timings. Use trusted inputs. A different CPU, OS, compiler, lockfile, machine load or Node version may change the ranking.
