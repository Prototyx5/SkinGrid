# Steam Grid

App Windows (Tauri 2, Rust, Svelte) pour choisir les images de sa bibliothèque Steam.

- `crates/steam-core` : comptes locaux, API Steam et SteamGridDB, famille, images posées dans Steam, stockage des clés. Aucune dépendance à l'interface.
- `src-tauri` : fenêtre et commandes appelées par l'interface.
- `src` : interface Svelte.

## Développer

    npm install
    npm run tauri dev
    npm run check
    cargo test -p steam-core

En version de développement, ces variables remplacent les vrais services par des faux :

- `STEAM_GRID_API_URL`, `STEAM_GRID_IMAGES_URL`, `STEAM_GRID_STORE_URL` : API Steam, SteamGridDB et boutique Steam.
- `STEAM_GRID_STEAM_DIR` (hors Windows) : dossier de Steam.
- `STEAM_GRID_SAVE_DIR` : dossier de téléchargement, sans fenêtre de choix.

## Compiler pour Windows depuis Linux

Il faut `mingw-w64` et la cible Rust `x86_64-pc-windows-gnu`.

    npm run tauri build -- --no-bundle --target x86_64-pc-windows-gnu

`WebView2Loader.dll` doit rester à côté de `steam-grid.exe`.
