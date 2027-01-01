<p align="center">
  <img src="docs/readme/fr/poster.webp" width="100%" alt="SkinGrid. Choisissez les images de votre bibliothèque Steam.">
</p>

<p align="center"><a href="README.md">English</a> · <b>Français</b></p>

<p align="center">
  SkinGrid est une app Windows gratuite qui met les images de <a href="https://www.steamgriddb.com">SteamGridDB</a> dans votre bibliothèque Steam.<br>
  Choisissez la jaquette, la bannière, le logo et l'icône de chaque jeu, puis appliquez-les en un clic.
</p>

<p align="center">
  <a href="https://github.com/Prototyx5/SkinGrid/releases/latest/download/SkinGrid.exe"><img src="docs/readme/fr/download.webp" height="52" alt="Télécharger pour Windows"></a><br>
  <sub>Un seul fichier, rien à installer. <a href="https://github.com/Prototyx5/SkinGrid/releases">Toutes les versions</a></sub>
</p>

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/fr/app.webp">
  <img src="docs/readme/fr/demo.webp" width="100%" alt="L'app : vos jeux à gauche, les images disponibles pour le jeu choisi à droite.">
</picture>

## Ce que vous pouvez faire

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/readme/fr/choose.webp" alt="Des jaquettes pour le même jeu, avec le nom de leur auteur. L'une est choisie.">
      <br><b>Choisir sur SteamGridDB</b><br>
      Jaquettes, jaquettes larges, bannières, logos et icônes, fixes ou animés. Cliquez sur le nom d'un auteur pour ne voir que ses images. Les images NSFW ont leur propre filtre. Vous pouvez aussi importer une image de votre ordinateur et la rogner.
    </td>
    <td width="50%" valign="top">
      <img src="docs/readme/fr/apply.webp" alt="Un jeu dont les images sont appliquées dans Steam.">
      <br><b>Appliquer dans Steam</b><br>
      Un clic met les images en place. Vous pouvez aussi les télécharger, et redémarrer Steam depuis l'app.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <img src="docs/readme/fr/find.webp" alt="La liste des jeux, limitée à ceux qui ne sont pas encore modifiés.">
      <br><b>Trouver ce qu'il reste à faire</b><br>
      Affichez seulement les jeux pas encore modifiés, y compris ceux que votre famille Steam partage avec vous.
    </td>
    <td valign="top">
      <img src="docs/readme/fr/remove.webp" alt="Le menu qui retire les images d'un jeu.">
      <br><b>Revenir en arrière</b><br>
      Retirez vos images d'un jeu ou de tous, et les images d'origine de Steam reviennent.
    </td>
  </tr>
</table>

## Pour commencer

Téléchargez [`SkinGrid.exe`](https://github.com/Prototyx5/SkinGrid/releases/latest/download/SkinGrid.exe) et ouvrez-le : il n'y a rien à installer. Il vous faut deux clés gratuites, à saisir dans l'app. Le **?** à côté de chaque champ montre comment les obtenir.

<details>
<summary><b>Obtenir votre clé Steam</b></summary>
<br>

1. Ouvrez [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) avec le compte qui possède vos jeux.
2. Pour le nom de domaine, écrivez `localhost`. Le compte doit avoir dépensé au moins 5 $.
3. Confirmez dans l'application mobile Steam, puis copiez la clé dans SkinGrid.

</details>

<details>
<summary><b>Obtenir votre clé SteamGridDB</b></summary>
<br>

Connectez-vous à [SteamGridDB](https://www.steamgriddb.com) avec votre compte Steam, ouvrez [Préférences, puis API](https://www.steamgriddb.com/profile/preferences/api), et copiez la clé dans SkinGrid.

</details>

<details>
<summary><b>Windows demande une confirmation, ou l'app ne s'ouvre pas</b></summary>
<br>

Le fichier n'est pas signé : Windows peut vous demander de confirmer. L'app a aussi besoin de Microsoft Edge WebView2, présent dans Windows 11 et sur la plupart des ordinateurs sous Windows 10.

</details>

## Bon à savoir

- **Vos clés restent sur votre ordinateur**, dans le Gestionnaire d'identification de Windows.
- **L'app ne voit jamais votre mot de passe Steam.** Pour voir les jeux de votre famille, vous vous connectez sur le site de Steam.
- **Vos images peuvent revenir toutes seules.** Si Steam les perd, SkinGrid peut les remettre à sa prochaine ouverture.
- **SkinGrid peut se mettre à jour tout seul.** Vous pouvez aussi télécharger chaque nouvelle version sur GitHub : vous choisissez, et l'app peut s'en souvenir.
- **Les images posées par d'autres outils sont reconnues**, sauf les icônes : vous pouvez les garder, les remplacer ou les retirer.
- **Les images NSFW sont masquées**, sauf si vous les demandez.

## Prévu

- **Directement depuis le site SteamGridDB.** Choisissez une image sur le site et envoyez-la à SkinGrid, sans rechercher le jeu dans l'app. Cela n'existe pas encore et n'a pas de date.

## Utilisation de l'IA

SkinGrid est fait avec l'IA. Je décide de ce qui entre dans l'app et je l'essaie sous Windows. Si quelque chose ne marche pas, [dites-le-moi](https://github.com/Prototyx5/SkinGrid/issues/new/choose).

## Développement

```
npm install
npm run tauri dev
npm run check
cargo test -p steam-core
```

Tauri 2, Rust et Svelte 5. Le reste est dans [CONTRIBUTING.md](CONTRIBUTING.md), en anglais : organisation du code, faux serveurs, compilation depuis Linux, publication.

[Licence MIT](LICENSE). Sans lien avec Valve ni SteamGridDB. Les noms et les images des jeux appartiennent à leurs propriétaires.
