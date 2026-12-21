# Contributing to HoverDock

Start with the [Windows setup](README.md#build-on-windows). Create a branch and keep each change focused. Describe what you tested and include a screenshot with sample data if the interface changed.

## Isolated development

These PowerShell variables let a debug build use disposable folders and simulated voice responses. They do not isolate system-level actions such as changing taskbar settings.

```powershell
$env:HD_USER_DATA = Join-Path $env:TEMP 'hoverdock-dev'
$env:HD_DESKTOP = Join-Path $env:TEMP 'hoverdock-desktop'
New-Item -ItemType Directory -Force $env:HD_USER_DATA, $env:HD_DESKTOP
$env:HD_VOICE_MOCK = '1'
npm run dev
```

## Checks

- Run `npm run ui` after editing `ui/`. Edit the source files, since the generated elements bundle is ignored.
- Run `npm run icons` after editing the icon list. Commit the generated `src/renderer/icons.js` with the generator changes.
- Run `npm test` and `npm run test:rust`. The ignored Rust tests need an installed Ollama model or access to the Windows shell.
- To exercise the layout fixture locally, install Playwright Core and its matching Chromium build. The fixture supplies sample app data and AI replies.

```sh
npm install --no-save --package-lock=false playwright-core
npx playwright-core install chromium
node tests/dock-layout.cjs
node tests/features.cjs
```

Write interface text in English in the pages and add its translation to every file in `src/renderer/lang`. Check reduced motion, keyboard navigation and narrow windows. Keep sensitive information out of screenshots and logs. Report private issues through the process in [SECURITY.md](SECURITY.md).
