# SSHTunnel4Tauri

Cross-platform SSH tunnel manager built with Tauri v2, React, TypeScript, and Tailwind CSS — a single codebase replacement for the macOS (Swift) and Windows (C#/WPF) native implementations.

## Requirements

- Node.js 18+ and pnpm (or npm)
- Rust stable toolchain (`rustup install stable`)
- macOS: Xcode command-line tools
- Windows: MSVC Build Tools + WebView2

## Quickstart

```bash
cd SSHTunnel4Tauri
pnpm install          # or: npm install
pnpm tauri dev        # dev build with HMR
pnpm tauri build      # release bundle (.dmg / .msi / .AppImage)
```

## Architecture

```
SSHTunnel4Tauri/
├── src/                     # React + Tailwind frontend
│   ├── App.tsx              # shell with tab navigation
│   ├── store.ts             # zustand state + Tauri event bridge
│   ├── types.ts             # shared domain types
│   ├── i18n.ts              # react-i18next setup
│   ├── locales/             # en.json, ko.json
│   └── views/               # panes and dialogs
└── src-tauri/               # Rust backend
    ├── src/
    │   ├── lib.rs               # Tauri builder + plugin wiring
    │   ├── models.rs            # SSHTunnelConfig, TunnelEntry, etc.
    │   ├── config_store.rs      # tunnels.json CRUD
    │   ├── ssh_process.rs       # spawn ssh, stream logs, auto-reconnect
    │   ├── ssh_config.rs        # ~/.ssh/config parser + writer
    │   ├── credentials.rs       # keyring (Keychain / DPAPI / Secret Service)
    │   ├── share.rs             # sshtunnel:// URL encode/decode
    │   ├── app_settings.rs      # preferences (JSON)
    │   ├── updater.rs           # GitHub Releases check
    │   ├── tray.rs              # system tray menu
    │   └── commands.rs          # Tauri IPC commands
    ├── Cargo.toml
    └── tauri.conf.json
```

## Feature parity

| Feature | Swift/macOS | C#/Win | Tauri |
|---|---|---|---|
| Tunnel CRUD + persisted JSON | ✅ | ✅ | ✅ |
| SSH process spawn (`-N -v`), 3s connection heuristic | ✅ | ✅ | ✅ |
| Auto-reconnect with backoff | ✅ | ✅ | ✅ (3s) |
| Port conflict detection | ✅ | ✅ | ✅ |
| Password auth via `SSH_ASKPASS` (unix) | ✅ | — | ✅ (unix) |
| Credential storage | Keychain | DPAPI | keyring crate |
| `~/.ssh/config` parser/editor | ✅ | ✅ | ✅ |
| `sshtunnel://` share/import | ✅ | ✅ | ✅ |
| System tray / menu bar | ✅ | ✅ | ✅ |
| en / ko localization | ✅ | ✅ | ✅ |
| GitHub Releases update check | ✅ | ✅ | ✅ (check only) |
| In-app auto-install | ✅ (DMG) | ✅ (MSI) | — (use `openUrl` to browser) |

## Data location

- macOS: `~/Library/Application Support/SSHTunnel/`
- Windows: `%APPDATA%/SSHTunnel/`
- Linux: `~/.local/share/SSHTunnel/`

`tunnels.json` format is identical to the native apps — you can copy the file between installations.

## Notes

- The `close` button hides the window instead of quitting; use the tray menu's **Quit** to fully exit.
- Auto-install from DMG/MSI is not implemented in the Tauri version (yet). Update check opens the release page in the user's browser.
- Password auth currently requires a TTY-less askpass helper that ships on macOS/Linux; Windows password auth falls back to the SSH prompt.
