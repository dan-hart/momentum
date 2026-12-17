# Voice Quick Add

On macOS 26 or iOS 26 and later, open **Settings → App & Integrations → Voice Quick
Add**. Enable it and grant microphone access. If the necessary Apple speech assets
are missing, setup downloads them. Capture requires a device and language supported by
Apple's speech transcriber and an available Apple Intelligence model. The setting
applies to the current device.

Hold the floating **Add Task** button on iOS or the **New Task** toolbar button on
macOS. Speak when **Listening** appears, then release to finish. Use **Voice Quick
Add** in the iOS View Options menu or macOS File menu to start without holding. iOS
also exposes the action to assistive technologies. At accessibility text sizes, the
Add Task button's hold still opens the Large Content Viewer. Use the voice action or
menu there.

> For House, book the chimney sweep and order furnace filters. Tag both Maintenance.

Momentum splits a request into separate tasks and saves them together without a
review screen. It uses an existing project when the spoken request can be matched,
and otherwise uses the ordinary destination for the current view. It applies exact
spoken tag matches and relevant existing tags to each task. It uses recognizable
dates and times for that task. Unknown or ambiguous metadata never creates a
project or tag. **Undo** removes the saved tasks as one batch. Edit individual tasks
afterward if a detail needs to change.

Recording stops after one minute. If the recording reaches its limit, extraction
fails, or saving fails, nothing is written and the transcript stays available to
select and copy until dismissed. Cancellation before saving discards the session.
Momentum keeps audio and transcripts in memory. Once Apple assets are available,
processing can run offline. Saved tasks follow the established task and sync rules.
Voice Quick Add does not create reminders or recurrence rules.

## Verification

Run the shared regressions and the native Apple suites from [Testing](TESTING.md).
To run the sample English and German transcripts through the local model on an
eligible Mac:

```sh
MOMENTUM_TEST_VOICE_MODEL=1 swift test --package-path macos/Packages/MomentumKit --filter VoiceQuickAddTests
```

Physical acceptance covers tap versus hold, release, switching audio routes,
permission denial and revocation, background and interruption cancellation,
VoiceOver and keyboard entry, live English and German recognition, and airplane
mode after setup. Measure hold recognition to listening and release to saved tasks
separately. Run with disposable tasks and settings.
