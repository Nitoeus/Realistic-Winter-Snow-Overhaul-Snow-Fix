<div align="center">
  <img src="assets/icon.png" alt="" width="88" height="88" />
  <h1>Realistic Winter & Snow Overhaul Snow Fix</h1>
  <p>Covers the Euro Truck Simulator 2 map itself in snow and fixes the surfaces that stayed green.</p>
  <p>
    <a href="https://github.com/Nitoeus/Realistic-Winter-Snow-Overhaul-Snow-Fix/releases/latest"><strong>Download</strong></a> ·
    <a href="CHANGELOG.md">Changelog</a> ·
    <a href="LICENSE">GPL-3.0</a>
  </p>
  <p><strong>English</strong> · <a href="README.tr.md">Türkçe</a></p>
  <img src="docs/images/en.png" alt="Snow Fix" width="480" />
</div>

> [!IMPORTANT]
> This is an add-on and does not work on its own. It works together with the main mod, **[Realistic Winter & Snow Overhaul](https://steamcommunity.com/sharedfiles/filedetails/?id=3857603791)**; install that first. It needs game version **1.62**. Do not use it together with map mods such as ProMods.

## Features

- **Snow on the map itself**, not only on the roads.
- **Fixes green surfaces** such as mossy rocks and grassy cliffs.
- **Built from your own game files:** the download contains no game maps.
- **Only the map DLCs you have** are covered.
- **English and Turkish.**

## Download

Get `Realistic-Winter-Snow-Overhaul-Snow-Fix-*.exe` from the [latest release](https://github.com/Nitoeus/Realistic-Winter-Snow-Overhaul-Snow-Fix/releases/latest). You need:

- Windows 10 or 11 (64-bit)
- Euro Truck Simulator 2, version 1.62
- The main mod, [Realistic Winter & Snow Overhaul](https://steamcommunity.com/sharedfiles/filedetails/?id=3857603791) (Steam Workshop)
- About 1.2 GB of free disk space

The file is not signed, so Windows SmartScreen may warn you. To check a download, compare it with `SHA256SUMS.txt` from the same release:

```powershell
Get-FileHash .\Realistic-Winter-Snow-Overhaul-Snow-Fix-*.exe
```

## Getting started

1. Open the program, check the game folder and press **Install**.
2. Start the game and open Mod Manager.
3. Enable Snow Fix and place it **above** Realistic Winter & Snow Overhaul.

Run the program again after buying a new map DLC.

**To remove it**, close the game, open the program and press **Remove mod**. You can also delete `Realistic Winter & Snow Overhaul Snow Fix.scs` from `Documents\Euro Truck Simulator 2\mod` yourself.

## Updates

When it opens, Snow Fix looks for a newer version on GitHub and only tells you about it. Nothing is downloaded; **Open download page** takes you to the release.

<p align="center"><img src="docs/images/update-en.png" alt="Update notice" width="480" /></p>

## Security and privacy

- Your game files are only read, never changed. The program writes one mod file to the mod folder and deletes only that file when you remove the mod.
- No administrator rights, no account, no tracking. The only connection to the internet is the update check on GitHub.
- Your language choice is kept in `%APPDATA%\Realistic Winter & Snow Overhaul Snow Fix`.

## Building

Needs [Rust](https://rustup.rs) with the MSVC build tools.

```powershell
cargo test
powershell -ExecutionPolicy Bypass -File scripts/release.ps1
```

The program is written to `releases/`.

**After a game update**, rebuild the change list and update the version in `package/manifest.sii` and `package/description.txt`:

```powershell
cargo run --release --bin build_payload -- "<game folder>" "<Snow Fix folder>"
```

`<Snow Fix folder>` is the unpacked, finished mod. The tool compares it with the original game files and stores only the bytes that differ. To build the mod package without the window:

```powershell
cargo run --release --example build_package -- "<game folder>" "<output folder>"
```

| Folder | Content |
| --- | --- |
| `src/services` | Finding the game, building the mod, updates |
| `src/ui` | The window |
| `src/bin` | The tool that makes the change list |
| `payload` | Change list and textures built into the program |
| `package` | Name, description and icon of the mod |

## License

The program's code is under the [GNU GPL v3.0](LICENSE) — © 2026 Nitoeus.

The license does not cover the textures and the change list in `payload`, the pictures, or anything that comes from the game. Euro Truck Simulator 2 and its content belong to SCS Software. This is an unofficial fan project, not affiliated with SCS Software.
