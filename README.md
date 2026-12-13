<div align="center">

# Defalt's Steam Cloud Manager

**Defalt's Steam Cloud Manager is an open-source desktop app for Windows x64. Built in Rust, it lets you list, download, and delete Steam Cloud files by game App ID.**

[![Release](https://img.shields.io/github/v/release/0xDefalt/steam-cloud-manager)](https://github.com/0xDefalt/steam-cloud-manager/releases/latest)
[![Build Windows](https://github.com/0xDefalt/steam-cloud-manager/actions/workflows/windows-release.yml/badge.svg?branch=main)](https://github.com/0xDefalt/steam-cloud-manager/actions/workflows/windows-release.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[**Download for Windows x64**](https://github.com/0xDefalt/steam-cloud-manager/releases/latest)

<img src="docs/screenshots/home.jpg" width="900" alt="Home screen in the Mocha theme with sidebar navigation, the App ID field, and the Steam Cloud file table">

</div>

## Features

- **Find a game by name** in the Steam Store and select it to fill in the App ID.
- **Connect by App ID** using your signed-in Steam desktop client. You can also enter the ID manually.
- **Browse files** by name, size, last modified date, and cloud status. The app also displays the storage quota used.
- **Download a local copy** to a folder of your choice.
- **Delete files in batches** with a confirmation dialog that lists the selected files.
- **Choose your language and theme** in Settings. The app supports English and Brazilian Portuguese, with Catppuccin Latte for light mode and Mocha for dark mode. English is the default, and preferences are saved between sessions.

**Getting started.** Download the `.exe` or `.msi` installer from the [latest release](https://github.com/0xDefalt/steam-cloud-manager/releases/latest). Open Steam and sign in. On **Home**, select **Find by name**, search for the game, and select a result. Click **Connect** to open its Steam Cloud files. You can also enter the App ID manually using the number immediately after `/app/` in the game's Steam Store URL.

**Cloud sync.** Steam removes local copies of deleted files and propagates the deletion during synchronization. The file list shows what the game exposes through `ISteamRemoteStorage`. Saves synced only through Steam Auto-Cloud may be missing from the app's list. You can check them on your [Steam account storage page](https://store.steampowered.com/account/remotestorage). [Steam Cloud documentation](https://partner.steamgames.com/doc/features/cloud)

## Build from source

To build on Windows x64, install Git, stable Rust with the `x86_64-pc-windows-msvc` target, the Visual Studio C++ Build Tools, and the Windows SDK. The interface uses `eframe` and `egui`, and the app accesses Steam Cloud through `steamworks`.

```powershell
git clone https://github.com/0xDefalt/steam-cloud-manager.git
cd steam-cloud-manager
cargo run --locked
cargo test --locked
cargo build --release --locked
```

The executable is written to `target/release/defalts-steam-cloud-manager.exe`. To launch it directly, place `steam_api64.dll` alongside it. Run `Get-ChildItem target/release/build -Recurse -Filter steam_api64.dll` to find the copy produced by the build.

To build with the release typeface, run `$env:CABINET_GROTESK_DIR = ./installer/Prepare-Fonts.ps1` before running Cargo. The script obtains Cabinet Grotesk directly from Fontshare under the [ITF Free Font License](https://www.fontshare.com/licenses/itf-ffl). The supplied font files stay in the ignored `target` directory. Builds without that variable use the bundled Geist fonts and work offline once Cargo dependencies are cached.

The [Windows installers workflow](.github/workflows/windows-release.yml) tests and packages the app on each push to `main`. A new version in `Cargo.toml` and `Cargo.lock` publishes two unsigned installers named `defalts-steam-cloud-manager-<version>-setup.msi` and `defalts-steam-cloud-manager-<version>-setup.exe`.

## Contributors

<a href="https://github.com/0xDefalt/steam-cloud-manager/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=0xDefalt/steam-cloud-manager" alt="Defalt's Steam Cloud Manager contributors">
</a>

To suggest an improvement or report a bug, open an [issue](https://github.com/0xDefalt/steam-cloud-manager/issues). For game-specific issues, include the app version, the App ID, and steps to reproduce the problem.

## License

This project is licensed under the [MIT License](LICENSE).
