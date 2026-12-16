# Repp

Repp is a gym companion app for Android. It is written in Rust on top of the Min SDK. The app has no Java code of its own: camera, sound and the few Android calls without a native interface are made from Rust. It needs Android 8.0 or newer.

## What it does

- Exercise library with 707 exercises without duplicates, each shown as a live, rotatable 3D male or female figure.
- Working muscles are highlighted in yellow; the rest of the body stays grey.
- Camera mode counts repetitions on the phone. The picture never leaves it.
- A coach speaks during a workout, in English and Tamil: counts, rest times and what comes next. The speech is made live on the phone (`src/tts.rs`), in two or three wordings a line.
- Search by name, other names, muscle and equipment; one continuous list by muscle and combination or by letter, with an index at the side.
- Routines, guided and active workouts, rest timer, history, nutrition and quests.

Exercise motion is generated in code (`src/motion/`), so no pre-rendered animation or video files are needed.

## Build

Requirements: Rust with the Android targets, Android NDK 28, Android SDK, Gradle 9.5 and JDK 17+.

The Min SDK is a path dependency in `Cargo.toml`. Check out Min next to this repo and point the three `min-*` paths at it.

```bash
cargo build --release --lib --target aarch64-linux-android
```

Copy `target/aarch64-linux-android/release/librepp_min.so` to `android/app/src/main/jniLibs/arm64-v8a/`, then run `gradle assembleRelease` inside `android/`.

### Voices

The speech network is in the repository, the voices are not. A voice is a small file made from a few seconds of speech, for which you need the speaker's permission:

```bash
python tools/voice/make_voice.py recording.mp3 android/app/src/main/assets/voice/siren.voice
```

The app looks for `siren.voice` and `archer.voice`. Without them it stays silent.

Desktop preview:

```bash
cargo run --bin preview
```

## Layout

- `src/` app screens, exercise data, motion engine and figure renderer glue
- `assets/exercises.csv` exercise list (name, equipment, muscles, instructions)
- `src/live.rs`, `src/pose.rs` camera, joints and the repetition counter
- `src/voice.rs`, `src/tts.rs` what the coach says, and the speech network
- `android/` Android project with the 3D bodies, the pose networks and the speech network
- `tools/` scripts that made the files in `assets` (Python)
- `vendor/jni/` patched copy of `jni` 0.22.4 (see `exception_check` in the code)
