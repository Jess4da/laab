# Windows support — design

## Intent

LAAB (Tauri 2 app in `desktop/`) is macOS-only. Make it build, run and feel native on Windows 10/11 x64 **from source** (`pnpm tauri dev`, `pnpm tauri build --no-bundle`), without regressing macOS.

## Goals

- `cargo check`, `cargo test` (in `desktop/src-tauri`) and `pnpm test` pass on Windows.
- `pnpm tauri dev -- --demo` starts and every feature that works in demo on macOS works on Windows, with the deviations below.
- Real-account mode opens an encrypted `laab.sqlite` with a key kept in Windows Credential Manager.
- MCP works: `laab.exe mcp` bridges stdio to the running app.
- `laab://chat/<id>` links focus the running app and open the chat.
- Notifications show as Windows toasts; clicking one opens its chat.
- HEIC photos display.
- Shortcuts, labels and fonts read as a Windows app.

## Non-goals (this round)

- Installer (NSIS/MSI), Authenticode signing, Windows release job, Windows entries in `latest.json`, auto-update on Windows.
- Taskbar unread badge (overlay icon).
- Raycast extension (Raycast has no Windows client).
- Windows ARM64.

## Anti-goals

- Any macOS behaviour change. Every Windows change is behind `cfg(windows)` / a platform check.
- New analytics properties carrying user data (AGENTS.md).
- Weaker storage of the database key than the macOS Keychain.

## Decisions (user)

| Topic | Decision |
|---|---|
| Title bar | Native Windows caption. Remove the macOS traffic-light/drag insets on Windows. |
| Database key | Windows Credential Manager via the `keyring` crate, same service `tech.softnetics.laab` / account `database-key`. |
| Scope | Run from source only. |
| HEIC | Convert to JPEG via Windows Imaging Component (WIC). |
| Notifications | Toasts with click-to-open-chat. |

## Decisions (builder's calls, marked)

- **[call]** SQLCipher on Windows: `rusqlite` feature `bundled-sqlcipher-vendored-openssl`, declared as a `cfg(windows)` target dependency so macOS keeps system OpenSSL-free `bundled-sqlcipher`. Needs Strawberry Perl on the build machine (Git Bash perl fails OpenSSL's Configure — observed).
- **[call]** MCP transport on Windows: named pipe `\\.\pipe\laab-mcp-<first 16 hex of sha256(data root path)>`, so demo, real and `LAAB_DATA_DIR` instances don't collide. Pipe is created with `reject_remote_clients(true)`; default pipe DACL (creator owner + SYSTEM + admins) stands in for the Unix 0600 file mode. Wire format unchanged (newline-delimited JSON-RPC).
- **[call]** MCP bridge on Windows starts LAAB itself by spawning `current_exe()` with no arguments (plus `--demo` when bridged in demo) instead of `open -g`.
- **[call]** Single instance: `tauri-plugin-single-instance` with feature `deep-link`, registered first; cold-start link read with `deep_link().get_current()`; `register_all()` on Windows so the `laab://` scheme works without an installer.
- **[call]** Toasts: `tauri-winrt-notification` (has `on_activated`). App id: `Toast::POWERSHELL_APP_ID` until an installer registers LAAB's AUMID (ponytail).
- **[call]** Platform signal in the webview: `navigator.userAgent.includes("Windows")` in one `desktop/src/lib/platform.ts`; no new npm dependency.
- **[call]** Thai-capable Windows font stack: `"Segoe UI Variable Text", "Segoe UI", "Leelawadee UI", Tahoma, sans-serif`.
- **[call]** MCP setup snippet shows a PowerShell-quoted command on Windows.
- **[call]** Add a `windows-latest` job to `.github/workflows/ci.yml` running `cargo test` and `pnpm test`, so Windows doesn't silently break again. Not a release job.

## Behaviour notes

- Data folder on Windows: `%APPDATA%\Laab` (already what `dirs::data_dir()` gives).
- File privacy: Unix 0600/0700 calls stay `cfg(unix)`; on Windows the per-user `%APPDATA%` ACL is accepted.
- HEIC needs Microsoft's "HEIF Image Extensions" + "HEVC Video Extensions". Without them, conversion returns `None` and behaviour equals today's (image shows broken).
- `RunEvent::Reopen`, traffic lights, fold animation: already macOS-gated, nothing to do.

## Left to the builder

Internal structure of each `cfg(windows)` block, error wording (Thai + English, matching existing strings), test fixtures.
