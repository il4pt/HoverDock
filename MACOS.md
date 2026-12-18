# HoverDock on macOS

Needs macOS 13.3 or later. Checked on an Intel Mac with macOS 15.

## Build

Install [Node.js](https://nodejs.org/) 22 or 24, [stable Rust](https://rustup.rs/) and the Xcode command line tools, then run:

```sh
npm ci
npm run build -- --bundles app --ci
```

The app is written to `src-tauri/target/release/bundle/macos/`. It is signed ad hoc, so it runs on the Mac that built it. Sharing it needs an Apple Developer ID signature and notarization. Use `--target universal-apple-darwin` for a build that also runs on Apple silicon.

If `cargo` stalls while downloading, set `CARGO_HTTP_MULTIPLEXING=false`.

## Shortcuts

| Keys | Action |
| --- | --- |
| Control + Option + Space | Open or close the island |
| Control + Option + Q | Quick wheel |
| Control + Option + K | Command palette |
| Control + Option + V | Clipboard history |

## Permissions

macOS asks the first time a feature needs one. They are listed in System Settings, Privacy & Security.

| Permission | Used for |
| --- | --- |
| Accessibility | Window Pocket and pasting dictated text |
| Automation | Spotify, Music, wallpaper, Terminal commands |
| Microphone | Voice |
| Screen Recording | Screenshot in the quick wheel |

A rebuilt ad hoc app counts as a new app, so macOS may ask again.

## Differences from Windows

- Music controls work with Spotify and Apple Music, not with browsers. Apple Music has no cover art.
- Not available: screen recording and clips, taskbar styling, fan and power profiles, per-app volume, GPU usage, startup app list, memory trimming, game mode and automatic updates.
- API keys are stored in a file that only your account can read. They are not encrypted.
