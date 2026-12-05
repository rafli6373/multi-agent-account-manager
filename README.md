# AI Multi Agent

A cross-platform **Windows & Android** multi-account isolation and quick-switching workspace for AI assistants, built with **Tauri 2**, Rust, and TypeScript.

> Forked from [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager) (Apache-2.0), customized with **3 UI languages (English, Bahasa Indonesia, 简体中文)**, renamed to **AI Multi Agent**, and streamlined specifically for **Windows** and **Android** builds.

---

## Highlights

- **3 Built-in Languages**: Switch anytime between **English**, **Bahasa Indonesia**, and **简体中文** (auto-detected from your device language, covering desktop UI, Windows system tray, and native Android UI).
- **Isolated Multi-Account Containers**:
  - **Windows**: Separate WebView2 `UserDataFolder` per account.
  - **Android**: Separate Android System WebView `MULTI_PROFILE` per account.
- **Supported AI Services**:
  - **Muse · Meta** — Isolated web sessions, native Noise/Protobuf direct chat, email detection, quota & extra-token tracking, and Space preview.
  - **Hark** — Isolated sessions, native direct messaging, browser PKCE sign-in, and daily/monthly quota sync.
  - **Cue (`cue.im`)** — Native RPC + Socket.IO streaming chat, multi-role agents, and browser OAuth sign-in.
  - **ChatGPT Dot** — Official OpenAI browser OAuth sign-in with native streaming chat.
  - **Xiaodou** — Native protocol chat with phone, QR, or Cookie sign-in.
  - **Custom AI Sites & External API / CLI Agents** — Add any HTTPS AI site (ChatGPT, Claude, Gemini, DeepSeek, Kimi, Grok) or connect OpenAI-compatible APIs and local CLI tools (Windows).
- **Multi-AI Group Chats**: Combine web accounts, direct-protocol accounts, OpenAI APIs, and local CLIs in one chat with **Parallel**, **Review**, and **A2A Relay** workflows, shared context, shared skills, and `@member` / `@all` mentions.
- **End-to-End Encrypted Sync (Windows ↔ Android)**:
  - **LAN + QR Code** (recommended on the same Wi-Fi): `AES-256-GCM` encrypted direct transfer over your local network; closes after 3 minutes or 3 downloads.
  - **Optional Cloudflare Relay**: Zero-knowledge encrypted transit for syncing across different networks (off by default; self-hostable via [`relay-worker/`](relay-worker)).
  - **WebDAV Sync**: Encrypted cloud sync via Nextcloud, AList/OpenList, NAS, or Nutstore.
  - **`.maam` Encrypted Backup**: Export and import accounts, session cookies, group chats, prompt shortcuts, and settings with incremental merge.
- **Per-Account Proxy Pools & Time Zones (Windows)**:
  - Built-in `sing-box` sidecar and proxy pool router supporting HTTP, SOCKS5, VMess, VLESS, SS, Trojan, Hysteria2, TUIC, latency testing, sticky sessions, failover, and TUN bypass.
- **Cookie Import & Session Health**:
  - Import cookies via Netscape `cookies.txt`, JSON array, or HTTP `Cookie:` header, with automatic session-expiry checks and one-click smart switching to the account with the most remaining quota.

---

## Download & Installation

Download the latest installers from [GitHub Releases](https://github.com/rafli6373/multi-agent-account-manager/releases):

| Platform | File | Requirements |
| --- | --- | --- |
| **Windows** | `account-manager-windows-x64-setup.exe` | Windows 10 / 11 (x64) |
| **Android** | `account-manager-android-universal-release.apk` | Android 7.0+ (Universal ABI) |

### Windows Notes

1. **Microsoft Defender SmartScreen ("Windows protected your PC")**:
   - Because this open-source build is not signed with a paid commercial code-signing certificate, Windows SmartScreen may show an *unrecognized app* warning on first run.
   - Verify the installer's SHA-256 against `platforms.windows.sha256` in `latest.json` on the Release page:
     ```powershell
     Get-FileHash .\account-manager-windows-x64-setup.exe -Algorithm SHA256
     ```
   - Click **More info** → **Run anyway** to install.
2. **WebView2 Runtime**: Pre-installed on Windows 11. On stripped or older Windows 10 installations, install the [Microsoft Edge WebView2 Evergreen Standalone Installer (x64)](https://developer.microsoft.com/microsoft-edge/webview2/).
3. **In-Place Upgrades**: Close the app from the system tray and run the new installer to upgrade directly. Account settings and isolated WebView profiles are stored separately in `%APPDATA%\com.ldjx.accountmanager\` and `%LOCALAPPDATA%\com.ldjx.accountmanager\`.

### Android Notes

1. **Install Unknown Apps**: Allow installing APKs from your browser or file manager when prompted.
2. **Android System WebView**: Multi-account isolation requires WebView `MULTI_PROFILE` support. If prompted, update **Android System WebView** (or Chrome) from the Play Store.
3. **In-Place Upgrades**: Release APKs signed with your repository's persistent signing keystore can be installed directly over older versions without losing accounts or chat history.

---

## Previews

### Windows Desktop

<p align="center">
  <img src="docs/screenshots/desktop-group-chat.png" alt="Multi-AI Group Chat" width="32%" />
  <img src="docs/screenshots/desktop-cookie-import.png" alt="Cookie Import" width="32%" />
  <img src="docs/screenshots/desktop-auto-approve-settings.png" alt="Desktop Settings" width="32%" />
</p>

<p align="center">
  <img src="docs/screenshots/windows-muse.png" alt="Windows Muse Multi-Account" width="49%" />
  <img src="docs/screenshots/windows-hark.png" alt="Windows Hark Multi-Account" width="49%" />
</p>

### Android

<p align="center">
  <img src="docs/screenshots/android-muse-accounts.png" alt="Android Muse Accounts" width="210" />
  <img src="docs/screenshots/android-hark-accounts.png" alt="Android Hark Accounts" width="210" />
  <img src="docs/screenshots/android-muse-chat.png" alt="Android Isolated Chat" width="210" />
  <img src="docs/screenshots/android-update-modal.png" alt="Android In-App Update" width="210" />
</p>

---

## Syncing Between Windows & Android

1. **LAN + QR Code (Fastest & Private)**:
   - On Windows, open **Sync → QR code / LAN** and click **Start sharing**.
   - On Android (same Wi-Fi), open **Me → Encrypted sync → Scan to sync** and scan the QR code.
   - All selected accounts, session cookies, group chats, direct chats, and prompt templates are merged automatically.
2. **Encrypted Backup (`.maam`)**:
   - Export an encrypted `.maam` file with a passphrase and import it on the other device.

---

## Building & Releasing (GitHub Actions)

This repository includes a streamlined workflow at [`.github/workflows/release.yml`](.github/workflows/release.yml) that builds **Windows (`.exe`)** and **Android (`.apk`)** only and publishes `latest.json` for in-app updates.

### Recommended Android Signing Secrets

Configure these 4 secrets under **Settings → Secrets and variables → Actions** so every Android release shares the same signing key (allowing in-place upgrades):

- `ANDROID_KEYSTORE_BASE64` — Base64-encoded PKCS12/JKS keystore
- `ANDROID_KEYSTORE_PASSWORD` — Keystore password
- `ANDROID_KEY_ALIAS` — Key alias
- `ANDROID_KEY_PASSWORD` — Key password

*(If not configured, the workflow automatically falls back to an ad-hoc signing key.)*

### Triggering a Release

- **Manual**: Go to **Actions → Build installers → Run workflow** (with `android_variant: release` and `publish_release: true`).
- **By Tag**: Update the version in `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock`, then push a `v*` tag:
  ```bash
  git tag v0.5.2
  git push origin v0.5.2
  ```

---

## Local Development

Requirements: **Node.js 22+**, **Rust 1.85+**, and **Android SDK / NDK 28+** (for Android builds).

```bash
npm ci
npm run build
npm run tauri -- dev
npm run tauri -- build --config src-tauri/tauri.desktop.conf.json
```

---

## Credits & License

- Upstream project: [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager)
- References: [qybaihe/botark](https://github.com/qybaihe/botark) & [Resinat/Resin](https://github.com/Resinat/Resin)
- Licensed under the [Apache-2.0 License](LICENSE).
