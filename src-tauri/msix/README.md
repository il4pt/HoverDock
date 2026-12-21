# Microsoft Store package

1. Open a developer account in [Partner Center](https://partner.microsoft.com/dashboard) and reserve the app name.
2. Copy **Package/Identity/Name**, **Publisher** and **PublisherDisplayName** from **Product identity** into `identity.json`.
3. Put FFmpeg in `bin/` ([how](../../bin/README.md)), then run:

```sh
npm run build -- --no-bundle --config src-tauri/ffmpeg.conf.json
npm run build:msix
```

4. Upload `src-tauri/target/msix/HoverDock-<version>-x64.msix`. The Store signs it.

The submission asks why the app needs `runFullTrust` (a desktop app that shows a window on top of others, controls media and reads hardware usage) and `userNotificationListener` (opt-in: shows notifications of other apps in the notch).

The packaged app keeps its settings apart from the installer version; move them with **Settings → Data → Backup**. The Store updates it, so its own updater stays off. Windows runs no code when the package is removed: turn off the Claude Code options in HoverDock first, or its entries stay in `~/.claude/settings.json`.
