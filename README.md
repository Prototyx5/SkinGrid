<img src="src-tauri/icons/icon.png" alt="" width="96">

# SkinGrid

A Windows app to choose the images of your Steam library, with artwork from [SteamGridDB](https://www.steamgriddb.com). [En français](#en-français).

- Lists the games you own and the ones your Steam family shares with you.
- Shows covers, wide covers and banners (grids, horizontal grids and heroes on SteamGridDB), with filters for NSFW and animated images.
- Applies images directly in Steam, or downloads them. The previous image can be restored.
- Restarts Steam for you, so that it shows the new images.
- Removes custom images, for one game or for all of them, to go back to Steam's original artwork.
- Recognizes custom images set by other tools, and can put your images back if Steam loses them.
- Finds the games you haven't customized yet.
- Tells you when a new version is available.
- Available in English and French.

## Getting started

Download `SkinGrid.exe` from the releases page and open it: there is nothing to install. The app needs Microsoft Edge WebView2, which is already part of Windows 11 and of most Windows 10 computers.

You need two free keys, which you enter in the app:

- a Steam key, from [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey);
- a SteamGridDB key, from your SteamGridDB preferences, under API.

The **?** next to each field shows how to get the key, step by step. Your keys stay on your computer, in Windows Credential Manager. To see your family's games, you sign in on Steam's own website, in a window of the app. The app never sees your password.

## En français

App Windows pour choisir les images de sa bibliothèque Steam, avec les images de [SteamGridDB](https://www.steamgriddb.com). Elle liste vos jeux et ceux de votre famille Steam, applique les images dans Steam ou les télécharge, peut les remettre si Steam les perd, et sait les retirer pour revenir aux images d'origine. L'interface existe en anglais et en français : la langue se choisit au premier lancement, puis dans les réglages.

Téléchargez `SkinGrid.exe` depuis la page des versions et ouvrez-le : il n'y a rien à installer. Il faut une clé Steam et une clé SteamGridDB, gratuites, à saisir dans l'app : le **?** à côté de chaque champ montre comment les obtenir. Elles restent sur votre ordinateur.

## Development

The app uses Tauri 2, Rust and Svelte 5. Code comments are in French.

- `crates/steam-core`: local accounts, Steam and SteamGridDB APIs, Steam family, images in Steam, key storage. It doesn't depend on the interface.
- `src-tauri`: window, and commands called by the interface.
- `src`: interface. Texts are in `src/lib/i18n`.

```
npm install
npm run tauri dev
npm run check
cargo test -p steam-core
npm run tauri build
```

In development builds, these variables replace the real services with fake ones:

- `STEAM_GRID_API_URL`, `STEAM_GRID_IMAGES_URL`, `STEAM_GRID_STORE_URL`: Steam API, SteamGridDB and Steam store.
- `STEAM_GRID_STEAM_DIR` (outside Windows): Steam folder.
- `STEAM_GRID_UPDATE_URL`: address of the latest release, as returned by GitHub.
- `STEAM_GRID_SAVE_DIR`: download folder, without the folder picker.

To build from Linux, install `mingw-w64` and the Rust target `x86_64-pc-windows-gnu`, then add `-- --target x86_64-pc-windows-gnu` to the build command. `WebView2Loader.dll` must then stay next to `SkinGrid.exe`.

To prepare a release, change the version in `package.json` and `src-tauri/Cargo.toml`, then publish a release with a tag such as `v0.5.1`. GitHub builds `SkinGrid.exe` and attaches it.

## License

[MIT](LICENSE). This project is not affiliated with Valve or SteamGridDB.
