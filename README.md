<p align="center">
  <img src="docs/readme/en/poster.webp" width="100%" alt="SkinGrid. Choose the images of your Steam library.">
</p>

<p align="center"><b>English</b> · <a href="README.fr.md">Français</a></p>

<p align="center">
  SkinGrid is a free Windows app that puts artwork from <a href="https://www.steamgriddb.com">SteamGridDB</a> in your Steam library.<br>
  Pick the cover, banner, logo and icon of each game, then apply them in one click.
</p>

<p align="center">
  <a href="https://github.com/Prototyx5/SkinGrid/releases/latest/download/SkinGrid.exe"><img src="docs/readme/en/download.webp" height="52" alt="Download for Windows"></a><br>
  <sub>One file, nothing to install. <a href="https://github.com/Prototyx5/SkinGrid/releases">All versions</a></sub>
</p>

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/en/app.webp">
  <img src="docs/readme/en/demo.webp" width="100%" alt="The app: your games on the left, the images available for the selected game on the right.">
</picture>

## What you can do

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/readme/en/choose.webp" alt="Covers for the same game, with the name of their author. One of them is chosen.">
      <br><b>Choose from SteamGridDB</b><br>
      Covers, wide covers, banners, logos and icons, still or animated. Click an author's name to see only their images. NSFW images have their own filter. You can also import an image from your computer and crop it.
    </td>
    <td width="50%" valign="top">
      <img src="docs/readme/en/apply.webp" alt="A game whose images are applied in Steam.">
      <br><b>Apply in Steam</b><br>
      One click puts the images in place. You can also download them, and restart Steam from the app.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <img src="docs/readme/en/find.webp" alt="The list of games, limited to the ones not customized yet.">
      <br><b>Find what's left to do</b><br>
      Show only the games you haven't customized yet, including the ones your Steam family shares with you.
    </td>
    <td valign="top">
      <img src="docs/readme/en/remove.webp" alt="The menu that removes the images of a game.">
      <br><b>Go back at any time</b><br>
      Remove your images from one game or from all of them, and Steam's original artwork returns.
    </td>
  </tr>
</table>

## Getting started

Download [`SkinGrid.exe`](https://github.com/Prototyx5/SkinGrid/releases/latest/download/SkinGrid.exe) and open it: there is nothing to install. You need two free keys, which you enter in the app. The **?** next to each field shows how to get them.

<details>
<summary><b>Get your Steam key</b></summary>
<br>

1. Open [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) with the account that owns your library.
2. For the domain name, type `localhost`. The account needs at least $5 of purchases.
3. Confirm in the Steam mobile app, then copy the key into SkinGrid.

</details>

<details>
<summary><b>Get your SteamGridDB key</b></summary>
<br>

Sign in to [SteamGridDB](https://www.steamgriddb.com) with your Steam account, open [Preferences, then API](https://www.steamgriddb.com/profile/preferences/api), and copy the key into SkinGrid.

</details>

<details>
<summary><b>Windows asks for a confirmation, or the app doesn't open</b></summary>
<br>

The file isn't signed, so Windows may ask you to confirm. The app also needs Microsoft Edge WebView2, which is part of Windows 11 and of most Windows 10 computers.

</details>

## Good to know

- **Your keys stay on your computer**, in Windows Credential Manager.
- **The app never sees your Steam password.** To show your family's games, you sign in on Steam's own website.
- **Your images can come back by themselves.** If Steam loses them, SkinGrid can put them back the next time you open it.
- **SkinGrid can update itself.** You can also download each new version from GitHub: you choose, and the app can remember your choice.
- **Images set by other tools are recognized**, except icons, so you can keep them, replace them or remove them.
- **NSFW images are hidden** unless you ask for them.

## Planned

- **Straight from the SteamGridDB website.** Pick an image on the site and send it to SkinGrid, without searching for the game again in the app. This doesn't exist yet and has no date.

## AI disclosure

SkinGrid is made with AI. I decide what goes into the app and I try it on Windows. If something doesn't work, [let me know](https://github.com/Prototyx5/SkinGrid/issues/new/choose).

## Development

```
npm install
npm run tauri dev
npm run check
cargo test -p steam-core
```

Tauri 2, Rust and Svelte 5. The rest is in [CONTRIBUTING.md](CONTRIBUTING.md): code layout, fake servers, building from Linux, releases.

[MIT license](LICENSE). Not affiliated with Valve or SteamGridDB. Game names and images belong to their owners.
