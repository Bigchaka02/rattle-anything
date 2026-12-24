# Get a Rattle compiler

Rattle has no download, and its full bootstrap takes four to six hours on 12 cores with 32 GiB of memory. To start, this tool should need only the first of its five stages: that one has every step that `build` runs. Nobody has built a port with it yet. Back to [Install](install.md#rattle).

| You have | Do this | You can then |
| --- | --- | --- |
| Any Linux, or a Mac with Docker | [Check a port](#check-a-port-without-a-compiler) | See what Rattle's front end refuses |
| The same, for some hours | [Build the first stage](#build-the-first-stage) | Build and run ports on x86-64 Linux, unoptimized |
| x86-64 Linux with AVX2 | [Finish the compiler](#finish-the-compiler) | Measure speed |

## Build the first stage

The first stage compiles and links, and it has no optimizer or prover. Only AnTT, which is a Rust program, runs while it is built. So an ARM machine can build it, though the compiler that comes out runs on x86-64 Linux only.

```sh
git clone https://github.com/anthropics/rattle
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
export RATTLE_HOME=$PWD/rattle/rattle
scripts/rattle.sh stage1
```

That commit, of 17 December 2026, is the one that was tried. The build needs rustup, git, a C compiler, and up to 4 GiB of memory for each job. `JOBS=2` sets how many run at once. Leave 10 GB of disk free: a part of the front end's work took 2 GB. If it stops, run it again: it goes on from there.

**How long.** It hasn't been run to the end yet. Rattle's library is 4.6 MB of the 17.3 MB of source that this stage reads, and took 90 minutes with two jobs on a cloud machine with four x86-64 cores. At that rate the front end takes five to six hours. The code generation after it wasn't measured, and neither was a Mac.

### On a Mac

An ARM container on Apple silicon runs AnTT natively. Give Docker as much memory as you can spare (Settings, Resources), plug the Mac in, and keep it awake with `caffeinate -s`.

```sh
docker run -it --name rattle -v rattle:/work -w /work ubuntu:24.04
# In the container:
apt-get update && apt-get install -y build-essential curl git
curl -sSf https://sh.rustup.rs | sh -s -- -y && . ~/.cargo/env
git clone https://github.com/anthropics/rattle
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
git clone https://github.com/Bigchaka02/rattle-anything
RATTLE_HOME=/work/rattle/rattle rattle-anything/scripts/rattle.sh stage1
```

To go on after a stop, run `docker start -ai rattle` and then the last line again. Copy the result out with `docker cp rattle:/work/rattle/rattle/build/stage1/bootstrap .`

**What was tried.** AnTT was built for ARM Linux and run in an emulator. On two of this stage's steps it gave the same bytes as on x86-64. These commands haven't been run on a Mac.

### Use it

On x86-64 Linux with AVX2, put the file at `build/stage1/bootstrap` in a checkout of the same commit, and set `RATTLE_HOME`. `build` finds it there, and builds with `RATTLE_OPT=baseline`, the one level that it has. Then run this repository's tests with it:

```sh
RATTLE_TEST_HOME=$RATTLE_HOME cargo test --test rattle_build
```

Its first run compiles Rattle's library. **Don't judge speed by this compiler,** since its code is unoptimized.

## Finish the compiler

Given a compiler, Rattle's own `bootstrap.sh` skips the slow first stage. It deletes `build/stage1`, so copy the file out first:

```sh
cp $RATTLE_HOME/build/stage1/bootstrap ~/rattle-stage1
cd $RATTLE_HOME && ./bootstrap.sh ~/rattle-stage1
```

## Check a port without a compiler

Rattle comes with a second front end, its reference, which runs in AnTT:

```sh
scripts/rattle.sh check rust/my-port-rs
```

It stages the port as `build` does, and lists each function that the reference refuses, with the reason. For a crate it needs `rattle-anything` on your `PATH`. The first run also translates Rattle's library, which takes an hour or two. After that a port takes three to five minutes. It reads types and names, and nothing runs. It checks no borrows and no contracts.

**It refuses some code that the compiler should take.** Of [262 common idioms](../tests/fixtures/rattle-idioms.rs) it refused 17, all of these forms. Rattle's own tests use each form but the last two. For those, we only read its source, which seems to take them:

| The reference refuses | Example |
| --- | --- |
| `impl Trait` as a parameter or a result | `fn all() -> impl Iterator<Item = u8>` |
| A comparison of two types | `value == "x"` for a `Value` |
| Text in a pointer | `Cow<str>`, `Box<str>`, `Rc<str>` |
| Exponents, and a precision passed as an argument | `{x:e}`, `{:.*}` |
| A closure or a method where a function is expected | `LazyLock::new(\|\| ..)`, `.map(str::trim)` |
| Locks and scoped threads | `lock().unwrap()`, `thread::scope` |
| An iterator as an object | `Box<dyn Iterator<Item = u8>>` |
| Two slices compared by `cmp` | `a.as_bytes().cmp(b.as_bytes())` |
| `to_string` on a range of text | `text[1..].to_string()` |
| `thread_local!` in a function | |

For the same reasons it refuses `js::is_marker_object`, `js::sort`, and `+`, `-` and `*` of `pynum`, which are generated helpers.

Anything else that it refuses is worth a look in Rattle's [notes on the dialect](https://github.com/anthropics/rattle/blob/main/rattle/tests/dialect/README.md).
