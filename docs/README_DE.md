# Rattle Anything

**Überträgt Code Stück für Stück nach [Rattle](https://github.com/anthropics/rattle) und prüft jedes Stück gegen das Programm, das es ersetzt.**

Rattle Anything zeichnet auf, was ein Programm tut, legt das Gerüst für eine Rattle-Portierung einer Einheit an, spielt dieselben Eingaben ab und zeigt die Unterschiede. Es läuft auf Ihrem Rechner, ohne Konto und ohne Telemetrie.

> Forschungsvorschau: Rattle wird nicht gepflegt und wurde keinem Sicherheitsaudit unterzogen. Der Rattle-Build dieses Werkzeugs lief noch nie mit dem echten Compiler.

## Installation

Nötig sind Cargo mit rustfmt und Clippy sowie ein C-Linker. Der Rattle-Compiler ist optional: Ohne ihn übersetzt rustc die Portierung.

```sh
cargo install --git https://github.com/Bigchaka02/rattle-anything
rattle-anything doctor
rattle-anything analyze .
```

## Grenzen

- Eine bestandene Prüfung ist ein Testergebnis, kein Beweis.
- Ein Rattle-Build läuft nur unter x86-64-Linux.
- Ein Rattle-Build ist nicht nachweislich speichersicher, und eine Panic darin beendet den Prozess.

Dies ist eine Kurzfassung. Alles Weitere steht im [englischen README](../README.md).

[MIT](../LICENSE-MIT) · [rust-anything](https://github.com/erkamyaman/rust-anything) © Erkam Yaman
