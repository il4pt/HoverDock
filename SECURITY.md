# Security and privacy

For a sensitive report, use the repository’s **Security → Report a vulnerability** option if enabled. Otherwise request a private contact from the maintainer without posting technical details publicly. Include the app version, platform, impact and minimal reproduction steps using synthetic data.

Do not upload application data folders, access tokens, voice recordings, clipboard history, private chat logs or screenshots with personal window titles.

## Data handling

- Local settings and optional saved chats may contain private data. Saved chat history is unencrypted.
- Windows attempts to protect provider keys with DPAPI. The fallback and non-Windows storage use reversible Base64 encoding. Protect the application data directory accordingly.
- Voice and cloud AI requests can contain recordings, recent messages and attached file content. CLI providers use your existing sign-in. Review their configuration before sharing files.
- Lyrics use LRCLIB. Weather uses Open-Meteo. Other features can fetch remote content such as site icons.
- Review commands and macros before running them. Only open the LAN file-sharing feature on a trusted network.
- Source builds leave the upstream auto-updater disabled. This repository contains no signing credentials.
