# Credits and licences

Repp uses work by others. The same list is shown in the app under Profile, Credits.

| Work | Used for | Licence |
|---|---|---|
| [Z-Anatomy](https://www.z-anatomy.com) by Gauthier Kervyn and Marcin Zielinski | Muscle areas in `android/app/src/main/assets/figure/male.fig` and `female.fig` | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |
| [BodyParts3D](https://lifesciencedb.jp/bp3d/), © The Database Center for Life Science | Anatomy that Z-Anatomy is built on | [CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/deed.en) |
| [MakeHuman / MPFB](https://static.makehumancommunity.org) | Skeleton of the 3D bodies | CC0 |
| [BlazePose](https://ai.google.dev/edge/mediapipe/solutions/vision/pose_landmarker) from MediaPipe, Google | Camera mode, `android/app/src/main/assets/models/`; converted to ONNX with `tools/convert_pose.py` | Apache 2.0 |
| [Pocket TTS](https://huggingface.co/kyutai/pocket-tts), Kyutai, with the [multilingual weights](https://huggingface.co/Thanushttk/pocket-tts-multilingual) by Thanushttk | Voice of the coach, `android/app/src/main/assets/voice/voice_*.bin`; taken from the [LiteRT export](https://huggingface.co/Serkali-sudo/Pocket-TTS-LiteRT-FP16) and stored in 4 and 8 bits with `tools/voice/` | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| [tract](https://github.com/sonos/tract), Sonos | Runs the pose network | MIT or Apache 2.0 |
| [TRELLIS.2](https://github.com/microsoft/TRELLIS.2), Microsoft | Made some of the 3D equipment in `gear.eqp` from pictures | MIT |
| [jni](https://github.com/jni-rs/jni-rs) | `vendor/jni`, changed in `exception_check` | MIT or Apache 2.0 |

Changes to Z-Anatomy: its muscle shapes were simplified, fitted to the Repp bodies and stored as a muscle number for each point of the skin.
`male.fig` and `female.fig` are therefore shared under CC BY-SA 4.0.
