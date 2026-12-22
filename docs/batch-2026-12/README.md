# December 2026 bridge audit

[Bindles](https://github.com/erkamyaman/rust-anything/pull/2309) reported these
reproductions against `bce03024`. The table keeps the contributor's original
observations and branch names for traceability. Counts in the evidence column
describe the original reproductions. They are not test totals for a release.

The audit covered representations on the wire, exception identity, C layout,
Go packages, JVM exports, effect detection, PHP arrays and shadow recordings.
A marks a wrong result or ABI mismatch, B a wrong verdict, and C a documentation
or input contract mismatch.

| # | Issue | Sev | Evidence that proved it | Branch |
| --- | --- | --- | --- | --- |
| 1 | Python port raised `ValueError` for the unit's own exception class; a builtin-named class passed `diff` as exact | A/B | `diff`: `expected ParseError, got ValueError`; `2/2 cases match` with `builtins.TypeError` | `pr/python-errors` |
| 2 | Python exception arguments dropped, `diff` still exact | A | `e.args ('negative', -2)` vs `('(negative, -2)',)` | `pr/python-errors` |
| 3 | C packed struct bridged with natural layout | A | `cc` sizeof 5/offset 1 vs generated 8/4 | `pr/c-safety` |
| 4 | C struct name defined twice: wrong layout silently chosen | A | 4-byte `Item` ported as 16-byte `Item` | `pr/c-safety` |
| 5 | C `char **` out-param resolved against the first string | A | 235/235 cases threw, 67 SIGSEGV | `pr/c-safety` |
| 6 | Go package split per file; cross-file struct refused | A | `Move` refused; analyze showed two units | `pr/go-package` |
| 7 | Go build tags ignored: `_windows.go` offered on linux | B | `analyze` listed it ready | `pr/go-package` |
| 8 | Go `type ID string` refused with a false reason | B | `not declared in this file`, though it is | `pr/go-package` |
| 9 | Java records/interfaces/enums/nested statics export nothing | A | `exports no functions` for each | `pr/java-exports` |
| 10 | Java `import static System.getenv` hides environment/clock | A | bridge ported `e` and `c` | `pr/effects-imports` |
| 11 | Kotlin `import ... as R` hides randomness | A | `r1` bridged; analyze counted 2, not 3 | `pr/effects-imports` |
| 12 | Python aliased import: analyze flags, bridge ports | A/B | analyze lines 9,12; bridge ported `env2` | `pr/effects-imports` |
| 13 | Ruby `$global` bridged, wrapper drops it | A | `$counter` absent from wrapper | `pr/effects-imports` |
| 14 | PHP `array<int,int>` carried as `Vec`, keyed array fails to decode | A | serde `invalid type: map, expected a sequence` | `pr/php-maps` |
| 15 | PHP `func_get_args()` silently ported as fixed arity | A | 6 vs 3 for `add_all(1,2,3)` | `pr/php-maps` |
| 16 | Shadow journal not readable by `record --inputs` | C | exit 2 `unknown field expected` | `pr/shadow-journal` |
| 17 | Ruby `Hash{Symbol => Integer}` doc promised support; code refuses | C | bridge refuses every Symbol | `pr/php-maps` |
| 18 | `serde_json::Value` doc said values cross as they are; marker objects revive | C | node got `7n`, `Date`, `-0` for plain objects | `pr/batch-record` |

## Reproduce the checks

From a trusted checkout of Rust Anything, run the targeted suites with the
corresponding language toolchains installed. Some tests skip runtime checks
when an interpreter or compiler is missing. Use `--nocapture` to see their messages.

```sh
cargo test --locked --lib
cargo test --locked --test c_structs --test go_structs --test java_exports
cargo test --locked --test audit2_effects --test audit2_go_c --test audit2_python
cargo test --locked --test effects --test unobserved_effects --test recording --test fuzz
cargo test --locked --test error_classes_jvm_php_ruby_cs --test php_record_autoload
cargo test --locked --test types_doc
```

## Limits

The checks target particular program shapes. Keep reviewing ABI layout for
unusual C declarations, package selection when Go build settings change, and
dynamic imports or aliases that a static analysis may miss. See the
[language status](../STATUS.md) for the difference between fixture tests and
real project runs.
