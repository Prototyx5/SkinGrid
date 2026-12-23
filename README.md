# Steam Grid

App Windows (Tauri 2, Rust, Svelte) pour choisir les images de sa bibliothèque Steam.

- `crates/steam-core` : comptes locaux, API Steam, stockage des clés. Aucune dépendance à l'interface.
- `src-tauri` : fenêtre et commandes appelées par l'interface.
- `src` : interface Svelte.

## Développer

    npm install
    npm run tauri dev
    npm run check
    cargo test -p steam-core

En version de développement, `STEAM_GRID_API_URL` et `STEAM_GRID_IMAGES_URL` remplacent les adresses de Steam et de SteamGridDB par un faux serveur.

## Compiler pour Windows depuis Linux

Il faut `mingw-w64` et la cible Rust `x86_64-pc-windows-gnu`.

    npm run tauri build -- --no-bundle --target x86_64-pc-windows-gnu

`WebView2Loader.dll` doit rester à côté de `steam-grid.exe`.
