# Voice Quick Add implementation plan

Voice Quick Add turns one spoken request into a batch of ordinary Momentum tasks. The
0.5.0 source branch is the base for macOS and iOS. Android and Linux capture are planned.

- Add structured Rust batch creation. Reuse single-task creation rules, validate
  destinations under the store lock, and publish one durable change with one Undo.
  Exercise a stale destination and failed save in an isolated store.
- Add shared Apple capture, on-device task extraction, and editable review in MomentumKit.
  Keep capture opt-in per device and audio and transcripts in memory. Keep the model
  independent of store mutations. Exercise routing with deterministic model fixtures.
- Wire the existing native Add controls to press and release, plus a start/stop action
  for accessibility. Add microphone settings, permissions, and English/German strings.
- Build both apps, run Rust and Swift tests, and record physical-device acceptance
  separately. Test real capture, model quality, and gesture timing on eligible hardware.
