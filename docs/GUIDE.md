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
| Alt + Shift + T | Copy text from the screen (Windows) |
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

## Claude Code and AI limits

Under **AI & Developer**, enable the Claude Code hooks, then turn on **Answer permission requests in the island**. The notch shows the tool and the full command or change. **Allow** stays off until you have scrolled to the end of a long request. Without an answer in one minute, Claude Code asks in the terminal as usual. Requests that are too long to show, questions and plans always go to the terminal.

**Show my Claude limits** reads the limits Claude Code gives to its status line. Your own status line keeps working. Codex limits come from its local session files.

## Calendars

Open **Workspace → Workspaces → Live calendars** and paste a secret iCal link. Google Calendar has it under Settings, your calendar, *Secret address in iCal format*. In Outlook, publish the calendar under Shared calendars and copy the ICS link. HoverDock refreshes it in the background and reminds you five minutes before an event. **Join** appears when the event has a meeting link.

## App notifications

**Settings → App notifications** shows Windows notifications in the notch. Windows asks for access once. **Mute app** hides one app. You can also hide the message text.

## Prompter and text from the screen

Write your text under **Workspaces → Prompter** and open it. Space plays and pauses, the arrow keys change the speed. It is hidden from screen sharing unless you turn that off.

Press Alt + Shift + T, drag over an area and Windows copies the text in it. **Translate** in the notification uses the AI key from **Voice**.

## Backup

**Settings → Backup** exports your settings, commands, tasks and pinned apps to one file. API keys, calendar links and clipboard history are not included. Importing replaces the current settings and restarts the app.

## Change a shortcut

Open **Settings → Shortcuts**, click a shortcut and press the new keys. Backspace removes it and Esc cancels. HoverDock warns when another app already uses the keys, or when they also type a character on your keyboard (AltGr counts as Ctrl + Alt). Clips and Voice have their own shortcuts on their pages.

## Language

HoverDock follows the system language. Choose English, German, Spanish, French, Russian or Turkish under **Settings → General**.

## Recording

Recording and replay need a build that includes [FFmpeg](../bin/README.md). The default source build leaves it out.
