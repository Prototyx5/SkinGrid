import type { en } from "./en";

export const fr: typeof en = {
  retry: "Réessayer",
  close: "Fermer",
  cancel: "Annuler",
  settings: "Réglages",
  version: (version) => `Version ${version}`,
  loadingLibrary: "Chargement de votre bibliothèque…",

  linkFailed: (target) => ` Impossible d'ouvrir ${target}.`,

  slots: { portrait: "Jaquette", landscape: "Jaquette large", hero: "Bannière" },
  slotHelp: {
    portrait: "L'image verticale de la bibliothèque. SteamGridDB l'appelle « grid ».",
    landscape: "L'image horizontale des jeux récents. SteamGridDB l'appelle « horizontal grid ».",
    hero: "La grande image en haut de la page du jeu. SteamGridDB l'appelle « hero ».",
  },

  header: {
    search: "Rechercher un jeu",
    library: "Bibliothèque",
    mine: "Mes jeux",
    family: "Famille",
    refresh: "Actualiser",
    refreshing: "Actualisation…",
  },

  library: {
    collapse: "Réduire",
    expand: "Agrandir",
    logOut: "Déconnecter",
    filtered: "Filtré",
    resize: "Faites glisser pour changer la largeur de la liste. Double-cliquez pour la rétablir.",
    onlyCovered: "Avec images SteamGridDB",
    toCheck: (count) => `Encore ${count} à vérifier…`,
    changes: "Afficher",
    all: "Tous les jeux",
    unchanged: "Pas encore modifiés",
    without: { portrait: "Jaquette d'origine", landscape: "Jaquette large d'origine", hero: "Bannière d'origine" },
    searching: "Recherche des jeux qui ont des images…",
    noMatch: "Aucun jeu trouvé",
    clearFilters: "Effacer la recherche et les filtres",
    pending: "Image choisie, pas encore appliquée",
    noGames: "Ce compte ne possède aucun jeu.",
    noFamilyGames: "Votre famille ne partage aucun autre jeu.",
  },

  family: {
    title: "Les jeux de votre famille",
    loading: "Chargement de la famille…",
    invite:
      "Connectez-vous à Steam pour voir les jeux que votre famille partage. La connexion se fait sur le site de Steam et reste sur cet ordinateur. Pour éviter de taper votre mot de passe, scannez le QR code de la page de Steam avec l'app Steam de votre téléphone.",
    logIn: "Se connecter à Steam",
  },

  game: {
    chosenGrid: "Jaquette choisie",
    apply: (count) => (count > 1 ? `Appliquer ${count} images` : "Appliquer dans Steam"),
    inSteam: "Appliqué dans Steam",
    preview: "Aperçu",
    pending: (slots) => `Pas encore dans Steam : ${slots.join(", ")}.`,
    applying: "Application…",
    applied: "C'est appliqué. Steam l'affichera après un redémarrage.",
    download: "Télécharger",
    downloading: "Enregistrement…",
    downloaded: (folder) => `Enregistré dans [${folder}](folder:saved)`,
    restore: "Remettre celles d'avant SkinGrid",
    restored: "Les images d'avant sont rétablies. Steam les affichera après un redémarrage.",
    chooseFirst: "Choisissez une image ci-dessous, puis appliquez-la dans Steam.",
  },

  images: {
    import: "Importer",
    importHelp: "Choisir une image sur cet ordinateur, en PNG, JPEG ou WebP",
    unchoose: "Ne plus choisir cette image",
    types: "Type d'image",
    none: "Aucune image avec ces filtres",
    nsfwOnly: "NSFW uniquement",
    animated: "Images animées",
    list: "Images proposées",
    size: "Taille des images",
    small: "Petites images",
    large: "Grandes images",
    display: "Filtres",
    noAnimated: "Sans images animées",
    removeFilter: (filter) => `Retirer le filtre : ${filter}`,
    current: "Dans Steam",
    chosen: "Choisie",
    remove: (slot) => `Retirer de Steam : ${slot}`,
    keepCurrent: "Garder l'image actuellement dans Steam",
    image: (number, author) => `Image ${number}${author ? `, par ${author}` : ""}`,
    by: (author, size) => `Par ${author}, ${size}`,
    isAnimated: "Animée",
    enlarge: "Agrandir",
    enlargeImage: (number) => `Agrandir l'image ${number}`,
    loading: "Chargement des images…",
    empty: "SteamGridDB n'a aucune image pour ce jeu avec ces filtres. Vous pouvez en importer une de cet ordinateur.",
    more: "Afficher plus d'images",
  },

  import: {
    title: "Importer une image",
    detected: (slot, sure) => `D'après sa forme, c'est ${sure ? "" : "plutôt "}une ${slot}. Vous pouvez la mettre ailleurs.`,
    suggested: "Détecté",
    crop: "Rogner à cette forme",
    frame: "Partie à garder. Déplacez-la avec les flèches, et changez sa taille avec + et −.",
    size: "Taille de la partie à garder",
    howTo: "Déplacez le cadre ou tirez ses coins.",
    right: "L'image a déjà la bonne forme.",
    wrong: "L'image n'a pas cette forme. Steam pourrait la couper ou l'étirer.",
    animated: "Cette image est animée : la rogner la figerait. Elle reste entière, et Steam pourrait la couper ou l'étirer.",
    result: (width, height) => `Résultat : ${width} × ${height}`,
    small: "Elle risque d'être floue dans Steam.",
    use: "Utiliser cette image",
    edit: "Déplacer ou rogner cette image",
  },

  viewer: {
    title: "Image en grand",
    position: (number, total) => `Image ${number} sur ${total}`,
    loading: "Chargement…",
    failed: "Cette image ne se charge pas.",
    previous: "Image précédente",
    next: "Image suivante",
    author: (name) => `, par ${name}`,
    choose: "Choisir cette image",
    chosen: "Déjà choisie",
  },

  connection: {
    title: "Connecter votre bibliothèque",
    accounts: "Comptes trouvés sur cet ordinateur",
    account: "Compte Steam",
    accountHint: "Adresse du profil ou SteamID64",
    steamKey: "Clé Steam",
    steamKeyHelp: "À créer sur [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey)",
    gridKey: "Clé SteamGridDB",
    gridKeyHelp: "À créer sur [steamgriddb.com, dans Préférences puis API](https://www.steamgriddb.com/profile/preferences/api). Elle est nécessaire pour choisir des images.",
    saved: "Enregistrée",
    newKey: "Nouvelle clé",
    pasteKey: "Collez votre clé",
    intro: "Il faut votre compte et deux clés gratuites. Le bouton ? montre comment obtenir chacune.",
    change: "Changer",
    howTo: "Comment l'obtenir",
    steamKeyUse: "Elle sert à lire la liste de vos jeux et reste sur cet ordinateur.",
    gridKeyUse: "Elle sert à chercher les images, fournies par [SteamGridDB](https://www.steamgriddb.com/), et reste sur cet ordinateur.",
    accountDetail: (found, games, family) =>
      `${found ? "Trouvé sur cet ordinateur. " : ""}${games > 1 ? `${games} jeux` : `${games} jeu`}${family ? `, et ${family} en famille` : ""}.`,
    showKey: "Afficher la clé",
    hideKey: "Masquer la clé",
    checking: "Vérification…",
    show: "Afficher mes jeux",
    save: "Enregistrer",
    privacy: "Vos clés restent sur cet ordinateur, dans le Gestionnaire d'identification de Windows.",
  },

  preferences: {
    language: "Langue",
    images: "Mes images dans Steam",
    keep: "Se souvenir de mes images",
    keepHelp:
      "L'app garde une copie de vos images personnalisées. Si Steam en perd une, l'app la remet à sa prochaine ouverture.",
    found: (count, games) =>
      `${count > 1 ? `${count} images` : "1 image"} sur ${games > 1 ? `${games} jeux` : "1 jeu"}, dans le [dossier de Steam](folder:steam). Cliquez sur une image pour ouvrir son jeu.`,
    imageOf: (slot, game) => `${slot} de ${game}`,
    unknownGame: "Ce jeu n'est pas dans vos listes",
    noImages: "Aucune image pour l'instant. Celles que vous appliquez à vos jeux apparaîtront ici.",
    close: "Fermer les réglages",
    tour: "Visite guidée",
    tourTime: "Dure environ 1 minute",
    startTour: "Lancer la visite",
    connection: "Compte et clés",
    unsaved: "Vos changements ne sont pas enregistrés.",
    discard: "Fermer sans enregistrer",
    stay: "Continuer",
  },

  removal: {
    open: "Retirer",
    removing: "Retrait…",
    explain: "Le jeu reprend l'image d'origine de Steam. Vous pourrez annuler.",
    all: (count) => `Les ${count} images`,
    undo: "Annuler le retrait",
    message: ({ removed, failed, game, slots = [] }) =>
      [
        removed &&
          (game && !failed
            ? `${game} : ${slots.map((slot) => fr.slots[slot]).join(", ")}, ${removed > 1 ? "images retirées" : "image retirée"} de Steam.`
            : `${removed > 1 ? `${removed} images retirées` : "1 image retirée"} de Steam.`),
        removed && "Steam les affiche peut-être encore jusqu'à son redémarrage.",
        failed &&
          `${failed > 1 ? `${failed} images n'ont pas pu être retirées` : "1 image n'a pas pu être retirée"}. Fermez Steam, puis réessayez.`,
        !removed && !failed && "Il n'y avait plus rien à retirer.",
      ]
        .filter(Boolean)
        .join(" "),
  },

  reset: {
    open: "Retirer toutes mes images",
    onlyNonSteam: "Ces jeux ont été ajoutés à la main dans Steam : ils n'ont pas d'image d'origine à reprendre.",
    title: (count) => (count > 1 ? `Retirer ${count} images de Steam ?` : "Retirer 1 image de Steam ?"),
    explain: (games) =>
      `${games > 1 ? `${games} jeux reprendront leurs images` : "1 jeu reprendra ses images"} d'origine. Voici ce qui sera retiré :`,
    fromElsewhere: (count) =>
      `${count > 1 ? `${count} de ces images n'ont pas été posées` : "1 de ces images n'a pas été posée"} par SkinGrid, mais par un autre outil ou à la main.`,
    nonSteam: (count) =>
      `${count > 1 ? `${count} images de jeux ajoutés à la main restent en place : ces jeux n'ont` : "1 image d'un jeu ajouté à la main reste en place : ce jeu n'a"} pas d'image d'origine.`,
    undo: "Vous pourrez annuler tant que SkinGrid reste ouvert. Ensuite, les images seront effacées pour de bon.",
    confirm: (count) => (count > 1 ? `Retirer ${count} images` : "Retirer 1 image"),
  },

  guide: {
    finish: "J'ai ma clé",
    pause: "Mettre l'animation en pause",
    play: "Relancer l'animation",
    steam: {
      title: "Obtenir votre clé Steam",
      steps: [
        [
          "Ouvrez la page des clés",
          "Allez sur [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) et connectez-vous avec le compte Steam de votre bibliothèque.",
        ],
        [
          "Remplissez le formulaire",
          "Pour le nom de domaine, écrivez simplement localhost. Acceptez les conditions, puis validez. Si Steam refuse l'accès, votre compte est peut-être limité : il faut y avoir dépensé au moins 5 $.",
        ],
        [
          "Confirmez sur votre téléphone",
          "Steam demande une confirmation dans son application mobile. Steam Guard doit donc être activé sur votre téléphone.",
        ],
        ["Copiez la clé", "La page affiche une suite de 32 lettres et chiffres. Copiez-la en entier, et ne la partagez avec personne."],
        ["Collez-la dans SkinGrid", "Collez la clé dans le champ Clé Steam, puis enregistrez. SkinGrid vérifie qu'elle fonctionne."],
      ],
    },
    grid: {
      title: "Obtenir votre clé SteamGridDB",
      steps: [
        [
          "Connectez-vous à SteamGridDB",
          "Allez sur [steamgriddb.com](https://www.steamgriddb.com/) et connectez-vous avec votre compte Steam. C'est gratuit.",
        ],
        [
          "Créez une clé",
          "Ouvrez [Préférences, puis API](https://www.steamgriddb.com/profile/preferences/api), et créez une clé si la page n'en montre pas encore.",
        ],
        ["Copiez la clé", "Copiez-la en entier, et ne la partagez avec personne."],
        [
          "Collez-la dans SkinGrid",
          "Collez la clé dans le champ Clé SteamGridDB, puis enregistrez. SkinGrid vérifie qu'elle fonctionne.",
        ],
      ],
    },
    scene: {
      signIn: "Se connecter avec Steam",
      signedIn: "Connecté",
      domain: "Nom de domaine",
      terms: "J'accepte les conditions",
      register: "Valider",
      newKey: "Nouvelle clé",
      confirm: "Confirmer",
      create: "Créer une clé",
      copied: "Copié",
      steamKey: "Clé Steam",
      gridKey: "Clé SteamGridDB",
    },
  },

  restart: {
    action: "Redémarrer Steam",
    busy: "Redémarrage de Steam…",
    done: "Steam redémarre",
  },

  putBack: {
    message: (count, games) =>
      `${count > 1 ? `${count} images avaient disparu de Steam et ont été remises` : "1 image avait disparu de Steam et a été remise"}${games.length ? ` : ${games.join(", ")}` : ""}.`,
    remove: "Retirer de Steam",
    keep: "Garder",
    failed: (reason) => `L'app n'a pas pu garder une copie de vos images. ${reason}`,
  },

  update: {
    title: "Version",
    available: (version) => `La version ${version} est disponible.`,
    download: "Voir la nouvelle version",
    later: "Plus tard",
    check: "Chercher une mise à jour",
    checking: "Recherche…",
    upToDate: (time) => `à jour (vérifié à ${time})`,
    latest: "SkinGrid est à jour",
    failed: "La recherche a échoué.",
    help: "Téléchargez le nouveau SkinGrid.exe et utilisez-le à la place de l'ancien. Vos réglages et vos clés sont conservés.",
  },

  tour: {
    welcome: "Bienvenue !",
    offer: "Voulez-vous une visite rapide ? Elle dure environ une minute, et vous pourrez la relancer depuis les réglages.",
    start: "Commencer la visite",
    skip: "Non merci",
    stop: "Passer",
    back: "Retour",
    next: "Suivant",
    finish: "Terminer",
    step: (number, total) => `${number} sur ${total}`,
    steps: {
      library: ["Vos jeux", "Cliquez sur un jeu pour voir ses images. Le menu et l'interrupteur filtrent la liste, et la barre à sa droite se déplace pour l'élargir."],
      source: ["Les jeux de votre famille", "Passez sur Famille pour voir les jeux que votre famille Steam partage avec vous."],
      slots: [
        "Trois types d'images",
        "La jaquette est l'image verticale de la bibliothèque, la jaquette large sa version horizontale, et la bannière la grande image en haut de la page du jeu.",
      ],
      import: ["Importer une image", "Vous avez déjà une image sur cet ordinateur ? Importez-la en PNG, JPEG ou WebP. L'app propose son type, et vous pouvez la rogner."],
      filters: ["Affichage et filtres", "Filtres montre seulement les images NSFW ou masque les images animées. À côté, changez la taille des images."],
      results: ["Choisir une image", "Cliquez sur une image pour la choisir. La loupe l'affiche en grand."],
      actions: ["Utiliser vos images", "Appliquez-les dans Steam ou téléchargez-les. Retirer fait revenir les images d'origine. Si Steam doit redémarrer pour les afficher, un bouton apparaît ici."],
      settings: ["Les réglages", "Retrouvez toutes vos images posées dans Steam, changez de langue, ou laissez l'app remettre une image que Steam a perdue."],
    },
  },

  errors: {
    missing_key: "Ajoutez votre clé Steam pour continuer.",
    invalid_key: "Steam a refusé cette clé. Vérifiez qu'elle est copiée en entier.",
    missing_grid_key: "Ajoutez votre clé SteamGridDB dans les réglages pour voir les images.",
    invalid_grid_key: "SteamGridDB a refusé cette clé. Vérifiez-la dans les réglages.",
    invalid_steam_id: "Ce compte n'est pas reconnu. Collez l'adresse du profil ou son SteamID64.",
    profile_not_found: "Aucun profil Steam ne porte ce nom.",
    private_library:
      "La liste des jeux de ce compte est privée. Utilisez la clé de ce même compte, ou rendez les détails de jeu publics dans Steam.",
    login_required: "Connectez-vous à Steam pour voir les jeux de votre famille.",
    login_cancelled: "La connexion à Steam a été annulée.",
    family_refused: "Vous êtes connecté, mais Steam refuse de donner la liste de votre famille à l'app.",
    wrong_account: "Vous vous êtes connecté avec un autre compte que celui des réglages.",
    no_family: "Ce compte ne fait partie d'aucune famille Steam.",
    steam_not_found: "Steam est introuvable sur cet ordinateur.",
    account_not_on_computer:
      "Ce compte Steam n'a jamais été utilisé sur cet ordinateur. Connectez-le d'abord dans Steam.",
    game_running: "Un jeu est en cours. Quittez-le avant de redémarrer Steam.",
    steam_still_open: "Steam ne s'est pas fermé. Fermez-le vous-même, puis réessayez.",
    unknown_image: "Cette image n'est pas utilisable. Choisissez un fichier PNG, JPEG ou WebP.",
    rate_limited: "Trop de requêtes envoyées. Réessayez dans quelques minutes.",
    timeout: "Le serveur met trop de temps à répondre. Réessayez dans un instant.",
    bad_response: "Le serveur a envoyé une réponse inattendue. Réessayez dans un instant.",
  },
  serverError: (code) => `Le serveur a répondu par l'erreur ${code}. Réessayez dans un instant.`,
  networkError: (cause) => `Connexion au serveur impossible (${cause}).`,
  storageError: (cause) => `Enregistrement impossible (${cause}).`,
  unknownError: (cause) => `Erreur : ${cause}`,
};
