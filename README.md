# LAAB for Windows (ลาบ)

The Windows port of [LAAB](https://github.com/softnetics/laab), a LINE client
built with Tauri (React and Rust) on
[line-rs](https://github.com/softnetics/line-rs). This fork,
[Jess4da/laab](https://github.com/Jess4da/laab), builds and releases LAAB for
Windows 10 and 11. The code is in `desktop/`;
[`desktop/README.md`](desktop/README.md) has the developer notes.

**On a Mac?** LAAB for macOS comes from
[softnetics/laab](https://github.com/softnetics/laab/releases/latest), not
from this fork.

![LAAB in demo mode, with made-up chats: the Work folder open in the chat list, and a group chat with an announcement, reactions, read receipts and a call](docs/screenshot.png)

> [!WARNING]
> LAAB is not made by LINE. Using an unofficial client can break LINE's terms
> of service, and LINE can restrict or ban the account.

## Install

Download `LAAB-<version>-windows-x64.exe` from this fork's
[Releases](https://github.com/Jess4da/laab/releases) (tags `windows-v…`), put
it in a folder of its own, and run it. It needs Windows 10 or 11 on x64 with
the WebView2 runtime, which Windows 11 and an up-to-date Windows 10 already
have.

- There's no installer: the `.exe` is the whole app. Keep it where it is,
  because each launch points `laab://` links at the copy you ran.
- The `.exe` isn't code-signed, so SmartScreen may warn the first time. Click
  **More info**, then **Run anyway**.
- It doesn't update itself. Download the next release and replace the `.exe`.

To build it yourself you need Rust, Node, pnpm, the MSVC build tools and
[Strawberry Perl](https://strawberryperl.com) (Git Bash's perl can't build
the encrypted database):

```powershell
cd desktop
pnpm install
pnpm tauri build --no-bundle   # src-tauri\target\release\laab.exe
```

More Windows notes are in [`desktop/README.md`](desktop/README.md#windows).

## Using it

Sign in with a QR code (scan it with LINE on your phone), or with your email
or phone number. **Ctrl+K** searches chats, messages and file names in what
has synced so far. Right-click a chat or a message for its commands.

## Your data

Everything lives in `%APPDATA%\Laab\`:

- `laab.sqlite` holds chats, messages, the search index and the LINE session.
  It's encrypted with SQLCipher, and the key is in Windows Credential Manager
  (`tech.softnetics.laab` / `database-key`).
- `cache/` holds photos, videos, files and profile pictures, encrypted with
  the same key. Stickers aren't encrypted because they're public files.
- A file you open in another app is a temporary copy that LAAB deletes when
  it quits. **แสดงในโฟลเดอร์** (Show in folder) saves a copy to Downloads
  instead.

The cache is capped at 2 GB. Past that, LAAB deletes the files you haven't
opened for the longest time (it keeps thumbnails) and downloads them again
when you open them. A file LINE has already deleted from its servers can't
come back. You can clear the whole cache from the ⋯ menu, and signing out
clears it too.

## Limitations

- Much of LAAB hasn't been tried with a real LINE account yet. The list is
  in [`desktop/README.md`](desktop/README.md#not-yet-tested-with-a-real-line-account).
- LINE's protocol has no public documentation, so a change on LINE's side
  can break LAAB without warning.
- x64 only, with no installer, code signing or automatic updates.
  Notifications appear under PowerShell's name, and HEIC photos need
  Microsoft's HEIF and HEVC extensions.

## Releasing

Windows releases are built by GitHub Actions
(`.github/workflows/windows-release.yml`). Start it from the Actions tab with
a version: it tests, builds `laab.exe` on a Windows runner, and publishes it
as the release `windows-v<version>`. **dry run** builds without publishing,
and the `.exe` shows up as a workflow artifact. It needs no secrets.

Upstream's macOS release workflow (`.github/workflows/release.yml`) stays in
the fork so changes from softnetics/laab merge cleanly, but it only runs in
softnetics/laab.

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE).
