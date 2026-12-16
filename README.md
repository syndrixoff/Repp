# Repp

Repp is a gym companion app for Android. It is written in Rust on top of the Min SDK, with a small Java layer for the MediaPipe pose camera.

## What it does

- Exercise library with 1,637 exercises, each shown as a live, rotatable 3D male or female figure.
- Working muscles are highlighted in yellow; the rest of the body stays grey.
- Routines, guided and active workouts, rest timer, history, nutrition and quests.

Exercise motion is generated in code (`src/motion/`), so no pre-rendered animation or video files are needed.

## Build

Requirements: Rust with the Android targets, Android NDK 28, Android SDK, Gradle 9.5 and JDK 17+.

The Min SDK is a path dependency in `Cargo.toml`. Check out Min next to this repo and point the three `min-*` paths at it.

```bash
cargo build --release --lib --target aarch64-linux-android
```

Copy `target/aarch64-linux-android/release/librepp_min.so` to `android/app/src/main/jniLibs/arm64-v8a/`, then run `gradle assembleRelease` inside `android/`.

Desktop preview:

```bash
cargo run --bin preview
```

## Layout

- `src/` app screens, exercise data, motion engine and figure renderer glue
- `assets/exercises.csv` exercise list (name, equipment, muscles, instructions)
- `android/` Android project and MediaPipe pose model
- `vendor/jni/` patched copy of `jni` 0.22.4 (see `exception_check` in the code)
