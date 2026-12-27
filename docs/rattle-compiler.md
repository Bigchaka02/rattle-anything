# Get a Rattle compiler

Rattle has no download, and its full bootstrap takes four to six hours on 12 cores with 32 GiB of memory. This tool needs two of its five stages. The first has every step that `build` runs, and the second adds the optimizer. Back to [Install](install.md#rattle).

| You have | Do this | You can then |
| --- | --- | --- |
| Any Linux, or a Mac with Docker | [Check a port](#check-a-port-without-a-compiler) | See what Rattle's front end refuses |
| The same, for about three hours | [Build the first stage](#build-the-first-stage) | Build and run ports on x86-64 Linux, unoptimized |
| The first stage, and x86-64 Linux with AVX2 | [Build the second](#build-the-second-stage), in about 25 minutes | Build optimized ports |

## Build the first stage

The first stage compiles and links, and it has no optimizer or prover. Only AnTT, which is a Rust program, runs while it is built. So an ARM machine can build it, though the compiler that comes out runs on x86-64 Linux only.

```sh
git clone https://github.com/anthropics/rattle
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
export RATTLE_HOME=$PWD/rattle/rattle
scripts/rattle.sh stage1
```

That commit, of 17 December 2026, is the one that was tried. The build needs rustup, git, a C compiler, and up to 4 GiB of memory for each job. `JOBS=2` sets how many run at once. Leave 10 GB of disk free: a part of the front end's work took 2 GB. If it stops, run it again: it goes on from there.

**How long.** Roughly three hours with four jobs on a cloud machine with four x86-64 cores and 15 GB of memory. The names took 48 minutes, the MIR 54, the survey 15 and the code 28, partly beside other work. The first phase, syntax, wasn't timed whole. Its samples suggest 40 minutes. A Mac wasn't measured.

The script reads Rattle's source in batches of 64,000 bytes and surveys 1,200 items at a time. Rattle's own defaults of 6,000 and 300 spend most of their time on loading the program again.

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

Its first run compiles Rattle's library, which takes two to four minutes and is then kept. After that a port takes about two seconds, and its bindings take as long as they do with rustc. **Don't judge speed by this compiler,** since the code that it makes is unoptimized.

## Build the second stage

This is the whole compiler, with the optimizer and the prover. The first stage builds it, so it needs x86-64 Linux with AVX2, and `make`:

```sh
scripts/rattle.sh stage2
```

It writes `build/rattle`, where `build` looks first, and `RATTLE_OPT` is then `O3` by default. If it stops, run it again.

**How long.** The 209 crates took 9 minutes on the machine above, and the jobs we looked at used under 200 MB each. Cargo then links in AnTT with full optimization, on one core: about 15 minutes and at least 3.3 GB.

**What it isn't.** Its own code is unoptimized, so it compiles more slowly than Rattle's finished compiler would. That is still quick: Rattle's library takes about a minute at `O3`, once, and a port a few seconds. It also hasn't rebuilt itself, which is how Rattle's bootstrap checks a compiler. For that, give the first stage to Rattle's own script. It deletes `build/stage1`, so copy the file out first:

```sh
cp $RATTLE_HOME/build/stage1/bootstrap ~/rattle-stage1
cd $RATTLE_HOME && ./bootstrap.sh ~/rattle-stage1
```

## Check a port without a compiler

Rattle comes with a second front end, its reference, which runs in AnTT:

```sh
scripts/rattle.sh check rust/my-port-rs
```

It stages the port as `build` does, and lists each function that the reference refuses, with the reason. For a crate it needs `rattle-anything` on your `PATH`. The first run also translates Rattle's library, which takes an hour or two. After that a port takes three to five minutes. It reads types and names, and nothing runs. It checks no borrows and no contracts. If you have the first stage, use `build` instead: it takes seconds and refuses less.

**It refuses some code that the compiler takes.** Of [262 common idioms](../tests/fixtures/rattle-idioms.rs) it refused 17, all of these forms. The compiler's first stage takes all 262:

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
