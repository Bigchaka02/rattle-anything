#!/bin/sh
set -e
cd "$(dirname "$0")"
out=$(mktemp -d)
javac -d "$out/orig" $(find ../../../../tests/fixtures/java/src/main -name '*.java') Common.java Orig.java
javac -d "$out/rust" $(find ../java -name '*.java') Common.java Rust.java
java -cp "$out/orig" Orig
java -Djava.library.path=../target/release -cp "$out/rust" Rust
