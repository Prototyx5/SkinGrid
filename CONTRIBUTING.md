# Development

The app uses Tauri 2, Rust and Svelte 5. Code comments are in French.

## Issues and pull requests

To report a bug or suggest an idea, [open an issue](https://github.com/Prototyx5/SkinGrid/issues/new/choose) and fill in the form. Pull requests start with a short checklist: go through it before you send. Never post your Steam or SteamGridDB key. For a security problem, [report it in private](.github/SECURITY.md) instead.

## Code

- `crates/steam-core`: local accounts, Steam and SteamGridDB APIs, Steam family, images in Steam, key storage. It doesn't depend on the interface.
- `src-tauri`: window, and commands called by the interface.
- `src`: interface. Texts are in `src/lib/i18n`.

## Commands

```
npm install
npm run tauri dev
npm run check
cargo test -p steam-core
npm run tauri build
```

## Fake services

In development builds, these variables replace the real services with fake ones:

- `STEAM_GRID_API_URL`, `STEAM_GRID_IMAGES_URL`, `STEAM_GRID_STORE_URL`: Steam API, SteamGridDB and Steam store.
- `STEAM_GRID_STEAM_DIR` (outside Windows): Steam folder.
- `STEAM_GRID_UPDATE_URL`: address of the latest release, as returned by GitHub.
- `STEAM_GRID_SAVE_DIR`: download folder, without the folder picker.

## Updates

The app replaces its own file (`crates/steam-core/src/install.rs`). The "Update test" workflow does it for real on Windows each time this code changes: normal update, new version that doesn't open, update installed at the next launch.

## Building from Linux

To build from Linux, install `mingw-w64` and the Rust target `x86_64-pc-windows-gnu`, then add `-- --target x86_64-pc-windows-gnu` to the build command. `WebView2Loader.dll` must then stay next to `SkinGrid.exe`.

## Releases

Change the version in `package.json` and `src-tauri/Cargo.toml` on `main`, then run the Release workflow with `publish` set to that version and the release notes filled in. It builds `SkinGrid.exe`, then creates the tag and the release with the file attached. With `publish` left empty, it only builds the app.
