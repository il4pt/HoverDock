# HoverDock user guide

[Build HoverDock](../README.md#build-on-windows) and start the app. Move the pointer to the top centre of the screen to open the island. Move away to close it.

## Make the island yours

Press **+** at the end of the tab row. Add or remove tabs, change their order and choose two Home cards. Press **Done** to save or **Esc** to cancel. Click the logo to get back to Home even if its tab is hidden.

## Everyday shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl + Alt + Space | Toggle the island |
| Ctrl + Alt + Q | Open the quick wheel |
| Ctrl + Alt + K | Open the command palette |
| / in Launcher | Search apps and links |
| Ctrl + N in Assistant | Start a chat |
| Esc | Go back or close |

## Music and focus

Start playback in a player that supports Windows media controls. In Music, drag the timeline to seek. The volume slider changes system volume. **Enable lyrics** sends the track title and artist to LRCLIB. Synced lines move with playback. Plain lyrics scroll manually.

Select Pomodoro, Timer or Stopwatch under **Focus**, choose a task if needed and press **Start**. The countdown remains visible when the island closes.

## Window Pocket

Open **Workspace → Workspaces**. Choose **Pocket** to minimise a window. Select **Pocketed** to see saved windows or search by title. **Restore** brings the window back.

## Assistant

Choose a provider before sending the first message. Start a new chat to change providers. Codex CLI and Claude Code use their existing sign-ins. Ollama requires an installed model. Add cloud provider keys under **Voice**.

- **Ask** answers a question.
- **Plan** shows a checklist. Use **Complete step** or **Undo** to track progress.
- **Graph** displays a flow diagram.
- **Review** lets you inspect suggested edits. Attach a UTF-8 file up to 24 KB, describe the change, then choose **Keep** or **Discard** for each part. **Copy patch** copies selected changes for one file. Review the patch before applying it yourself.

These views depend on the format of the model’s reply. Other responses appear as text or code. Saving chats on this PC is optional and unencrypted. Read [Security and privacy](../SECURITY.md) before attaching files.

## Recording

Recording and replay need a build that includes [FFmpeg](../bin/README.md). The default source build leaves it out.
