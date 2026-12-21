<p align="center">
  <img src="src/assets/icon.png" alt="HoverDock logo" width="88" height="88">
</p>

<h1 align="center">HoverDock</h1>

<p align="center">
  Your desktop, in reach.<br>
  HoverDock brings media, AI, quick actions and focus tools into one desktop island for Windows.
</p>

<p align="center">
  <a href="https://hoverdock.wtf">Website</a> ·
  <a href="#build-on-windows">Build from source</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="LICENSE">MIT license</a>
</p>

<p align="center">
  <img alt="Version 4.1.0" src="https://img.shields.io/badge/version-4.1.0-615d51?style=flat-square">
  <img alt="Windows x64" src="https://img.shields.io/badge/platform-Windows%20x64-292827?style=flat-square">
  <img alt="Rust and Tauri" src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-54534f?style=flat-square">
  <img alt="MIT License" src="https://img.shields.io/badge/license-MIT-615d51?style=flat-square">
  <a href="https://discord.gg/kwwB2J9BRv"><img alt="Discord Support Server" src="https://img.shields.io/badge/Discord-Support%20Server-45423a?style=flat-square&amp;logo=discord&amp;logoColor=white"></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.svg">
  <img src="docs/images/features-dark.svg" width="100%" alt="HoverDock features: Music, Quick Wheel, Window Pocket, AI Assistant, Focus and Home">
</picture>

![Music controls and synced lyrics on the island](docs/images/island-music.webp)

## What's new

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/history-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/history-light.svg">
  <img src="docs/images/history-dark.svg" width="100%" alt="Recent releases from 4.0.7 to 4.1.0. See the changelog for details.">
</picture>

## Try it

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/keys-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/keys-light.svg">
  <img src="docs/images/keys-dark.svg" width="100%" alt="Ctrl + Alt + Space opens the island. Ctrl + Alt + Q opens the quick wheel. Ctrl + Alt + K opens the command palette.">
</picture>

- **Home** lets you choose two cards, rearrange tabs and pin apps. A focus timer stays visible when the island closes.
- **Quick Wheel** puts eight actions around your pointer. Choose a different layout for your editor, browser or game.
- **Window Pocket** minimises a window and lists it under Pocketed. Search by app or title to restore it.
- **Assistant** supports Codex CLI, Claude Code, Ollama, OpenAI, Gemini and Groq. Attach a UTF-8 file up to 24 KB. Review proposed changes and copy the hunks you keep. You apply the patch yourself.
- **Music** uses Windows media controls. Enable synced lyrics to follow the current line as you play or seek.

<details>
<summary>Home, Assistant and Window Pocket screenshots</summary>

![Home](docs/images/home.png)
![Assistant](docs/images/island-ai.webp)
![Window Pocket](docs/images/pocket.webp)

</details>

## Build on Windows

Use 64-bit Windows 10 or 11, [Node.js](https://nodejs.org/) 22 or 24, [stable Rust](https://rustup.rs/) with the MSVC toolchain, Microsoft C++ Build Tools with the Windows SDK, and WebView2. See [Tauri prerequisites](https://tauri.app/start/prerequisites/) for installation steps.

Run these commands in the folder containing `package.json`. Quit any running copy of HoverDock before starting the development app.

```sh
npm ci
npm run dev
```

Quit the development app before building an unsigned Windows installer.

```sh
npm run build -- --bundles nsis --ci
```

Look under `src-tauri/target/release/bundle/nsis/`. Both npm commands generate the Assistant assets first. If you use Cargo directly, run `npm run ui` first. The desktop app needs no API key to start.

**Optional FFmpeg** is excluded from the default installer. Recording, instant replay and some conversions need it. [Build with FFmpeg](bin/README.md).

**Updates** are disabled in source builds by default. The optional Cargo feature `upstream-updates` targets the original HoverDock feed in Windows release builds. Leave it off for forks.

**Microsoft Store**: `npm run build:msix` packs the release build as an MSIX. [Store steps](src-tauri/msix/README.md).

**macOS** has its own [build and usage notes](MACOS.md).

**Linux** has an experimental build configuration. Windows-specific features include Window Pocket, taskbar integration and recording. Only Windows x64 was checked for this source package.

## Tests

```sh
npm run ui
npm test
npm run test:rust
```

See [Contributing](CONTRIBUTING.md) for browser tests and isolated development settings.

## Project map

| Path | Contents |
| --- | --- |
| `src-tauri/src/` | Rust backend, settings, windows, platform integrations and feature handlers |
| `src-tauri/helper/` | PowerShell and C# helpers for Windows |
| `src/renderer/` | HTML, CSS and JavaScript for each window |
| `src/renderer/lang/` | One dictionary per interface language, `English\|translation` per line |
| `ui/` | React components for Assistant, built with esbuild and Tailwind and loaded when the tab opens |
| `scripts/` | Icon generation, UI build, update signing and MSIX scripts |
| `tests/` | JavaScript tests and the dock layout fixture |

## Privacy

The app handles clipboard history, window titles, tasks and other local data. Optional weather and lyric lookups send location or track details to their services. Cloud AI and voice features send content to the selected provider. Use a locally hosted Ollama model for local inference. Chat persistence is opt-in and unencrypted. [Read the security notes](SECURITY.md) before sharing diagnostics.

## License

HoverDock is available under the [MIT license](LICENSE). See [third-party notices](THIRD_PARTY.md) for bundled components, icons and optional tools.
