# Reader

English · [Tiếng Việt](README.md)

Read novels during work hours while it looks like you're working with Claude.

Reader is a book reader (EPUB, PDF, FB2, MOBI, TXT, RTF) for Linux, Windows and macOS. Its interface mimics Claude desktop: "sessions" on the left, the text in the middle, and a chat-like input box at the bottom. The UI is available in English and Vietnamese. Built with Tauri 2 (Rust + the OS's own webview) and plain TypeScript; installers are about 4–10 MB.

![Reader in English](docs/screenshot-en.png)

## Install

Download from [Releases](https://github.com/baodt278/reader-desktop/releases):

| OS | File | Notes |
|---|---|---|
| Ubuntu 22.04+, Debian 12 (amd64) | `Reader_<version>_amd64.deb` | `sudo apt install ./Reader_0.2.0_amd64.deb`, then open "Reader" from the app menu or run `reader` |
| Windows 10/11 (x64) | `Reader_<version>_x64-setup.exe` | Not code-signed: SmartScreen will warn, click **More info → Run anyway**. Installs per user, no admin rights needed |
| macOS 10.15+ (Intel and Apple Silicon) | `Reader_<version>_universal.dmg` | Not signed: drag Reader into Applications, then **right-click → Open** the first time (or `xattr -dr com.apple.quarantine /Applications/Reader.app`) |

The Windows and macOS builds are produced automatically by GitHub Actions but haven't been tested much on real machines yet. Please open an issue if something breaks.

## Features

- **Book folder:** defaults to your Documents folder. The left column shows a tree with only book files (`.epub`, `.pdf`, `.fb2`, `.fb2.zip`, `.fbz`, `.mobi`, `.prc`, `.azw`, `.txt`, `.rtf`).
- **Reading list:** recently opened books with progress. On launch, the last book reopens at the exact paragraph you were reading.
- **Chapters and contents** panel (`T`). Aa → "Chapters": **One at a time** (default, with previous/next buttons) or **Continuous** (keep scrolling into the next chapter). ←/→ jump between chapters in both modes. TXT/RTF without a table of contents are split on lines like "Chapter 12" or "Chương 12", or into ~15,000-character parts.
- **TXT:** detects the encoding (UTF-8, UTF-16, Windows-125x…) and re-joins hard-wrapped lines.
- **Search in book**, accent-insensitive (Ctrl/⌘+F).
- **Updates:** once a day Reader checks GitHub Releases (toggle in Aa → "Updates", or "Check now"). When a new version exists, a card appears in the left column. Click **Update**: Reader downloads the installer, verifies GitHub's SHA-256 digest, then installs it. On Linux that's `pkexec apt-get install` (asks for your password); on Windows the installer opens and Reader closes; on macOS the `.dmg` opens for you to drag into Applications. Nothing is installed without your click.
- **Language:** English or Vietnamese (Aa → "Ngôn ngữ / Language"). The first launch follows your OS language.
- **Text settings** (Aa): font size, line height, column width, reading and interface fonts (bundled or installed), alignment, Auto/Light/Paper/Dark themes. Changing settings keeps your place.

## Shortcuts

On macOS use ⌘ instead of Ctrl.

| Key | Action |
|---|---|
| ← / → | Previous / next chapter |
| Space, PageUp/PageDown, ↑/↓ | Scroll |
| Ctrl + / Ctrl − / Ctrl 0 | Bigger / smaller / default font size |
| Ctrl+O | Open file |
| Ctrl+F | Search in book |
| T | Contents |
| Ctrl+B | Toggle left column |
| F11 | Full screen |
| Esc | Close popover / panel |

Your data (progress, settings, parsed books) lives in the app data folder (`~/.local/share/dev.local.reader/` on Linux). Original book files are never modified.

## Development

You need Node 22.18 or newer and Rust; on Ubuntu also `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev`.

```bash
npm install
npm run tauri dev      # run the app with hot reload
npm run tauri build    # build an installer for the current OS
./check.sh             # every check and test, the same command GitHub runs
```

`npm run dev` (port 1430) runs in a normal browser with a mock backend (`src/devmock.ts`). Add `?demo` (plus `&theme=dark`, `&notoc`, `&lang=en`) for the fixed sample data in `docs/demo/` used for screenshots.

Releasing: `python3 tools/set_version.py 0.3.0`, write the [changelog](CHANGELOG.md), then push the tag `v0.3.0`. The workflow in `.github/workflows/build.yml` runs the checks, builds `.deb`, `-setup.exe` and a universal `.dmg`, and creates the release only when all three are there.

The documents are in Vietnamese: [requirements](docs/REQUIREMENTS.md), [architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md), [design](docs/DESIGN.md), [code style](docs/CODE_STYLE.md), [releasing](docs/RELEASING.md), [lessons](docs/LESSONS.md).

## Limitations

- Scanned PDFs (no text layer) can't be read; multi-column PDFs may come out in the wrong order.
- DRM-protected MOBI/AZW, AZW3 (KF8) and KFX aren't supported. Images in books are not shown.
- Windows/macOS builds are unsigned (see Install).

## License

[MIT](LICENSE)
