# rattle-anything

@docs/pitfalls.md

Ports are Rattle (`src/port.rt`), and this tool is Rust. What is about Rattle is in `src/rattle.rs` and `src/rattle/`.
What works today: `docs/STATUS.md`. Choices and their reasons: `DECISIONS.md`. Before finishing a change: `cargo fmt`,
`cargo clippy --all-targets -- -D warnings`, the area's tests (`scripts/test-area.sh`), and update `docs/STATUS.md`
when what works changed.
