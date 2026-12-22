---
title: Port Kotlin to Rust
description: Port a Gradle module's top-level functions and @JvmStatic methods to Rust through the Java bridge, on the desktop JVM or on Android.
---

# Kotlin

| | |
| --- | --- |
| Unit | a Gradle module of top-level functions and `@JvmStatic` methods |
| Bridge | the Java bridge: typed JNI in Java wrapper classes calling the compiled Kotlin statics |
| Today | Unit bridges, on the desktop JVM and on Android. Use `app record` and `app replay` for a whole app run by its command. |
| Status | Tested on a Gradle unit fixture: `analyze`, detection, JNI-shaped exports, bridge, record and diff; needs `kotlinc` on PATH; CI on macOS only |

A Gradle module with `.kt` sources and no `.java` sources is Kotlin; a mixed module stays Java, and `--lang` overrides it. Types come from the Kotlin signatures. The bridge is the Java one: `record` and `diff` compile the Kotlin sources with `kotlinc` and call them through a generated reflection driver, and the port is called from typed JNI in Java wrapper classes. Batches are `FnBatch(items)`, the generated Java class called without `new`; close them when done.

For Android, `rattle-anything build <crate> --profile android` builds the same JNI library with the NDK for `arm64-v8a`, `armeabi-v7a` and `x86_64` (or the `--abi` values you pass) into `<crate>/jniLibs/<abi>/`; `--api` sets the API level (minimum 26). Gradle looks in `src/main/jniLibs` by default, so pass `--jni-libs app/src/main/jniLibs` or add `<crate>/jniLibs` to `sourceSets.main.jniLibs.srcDirs`. `record --profile android` runs the original Kotlin unit under ART on a connected device and `diff --profile android` replays the cases against the `.so` built for the device's ABI; both need `adb`, a device, `kotlinc` and an SDK with build-tools and a platform. The profile covers logic units: Activity, Compose or XML UI, lifecycle and SDK-only classes stay in Kotlin. On a host, `record` and `diff` keep using the desktop JVM.

## Extra compiler options

Set `RATTLE_ANYTHING_KOTLINC_ARGS` to append options when compiling the original Kotlin sources. Use trusted options only. For example, `-Xjvm-default=all;-Xfriend-paths=C:\project files\build\classes` passes two arguments. Use absolute paths. Spaces stay inside each argument, empty entries are skipped and there is no shell quoting. Each semicolon separates arguments, so a literal semicolon cannot appear in an option.

The harness uses argument files for long `kotlinc` invocations. On Windows it also uses them for long `java` and `javac` commands. Each entry must fit on one line. The Kotlin compiler and `javac` read UTF-8. For long Windows `java` commands, use ASCII paths for projects and dependencies or shorten the classpath so the launcher can receive arguments directly.

The full details are in [`docs/languages.md`](https://github.com/Bigchaka02/rattle-anything/blob/main/docs/languages.md) and [Types](https://github.com/Bigchaka02/rattle-anything/blob/main/docs/types.md#kotlin).
