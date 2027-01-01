import { gameList, type en } from "./en";

export const fr: typeof en = {
  retry: "Réessayer",
  close: "Fermer",
  cancel: "Annuler",
  settings: "Réglages",
  version: (version) => `Version ${version}`,
  loadingLibrary: "Chargement de vos jeux…",

  linkFailed: (target) => ` Impossible d'ouvrir ${target}.`,

  slots: { portrait: "Jaquette", landscape: "Jaquette large", hero: "Bannière", logo: "Logo", icon: "Icône" },
  slotHelp: {
    portrait: "Image verticale de la bibliothèque (« grid » sur SteamGridDB)",
    landscape: "Image large des jeux récents (« horizontal grid » sur SteamGridDB)",
    hero: "Grande image en haut de la page du jeu (« hero » sur SteamGridDB)",
    logo: "Nom du jeu, posé sur la bannière (« logo » sur SteamGridDB)",
    icon: "Petite image de la liste des jeux (« icon » sur SteamGridDB). Steam peut la remplacer : SkinGrid propose alors de la remettre.",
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
    resize: "Glisser pour changer la largeur, double-clic pour rétablir",
    onlyCovered: "Avec images SteamGridDB",
    toCheck: (count) => `Encore ${count} à vérifier…`,
    changes: "Afficher",
    all: "Tous les jeux",
    unchanged: "Pas encore modifiés",
    without: {
      portrait: "Jaquette d'origine",
      landscape: "Jaquette large d'origine",
      hero: "Bannière d'origine",
      logo: "Logo d'origine",
      icon: "Icône d'origine",
    },
    searching: "Recherche des jeux avec images…",
    noMatch: "Aucun jeu trouvé",
    clearFilters: "Tout afficher",
    pending: "Pas encore appliquée",
    noGames: "Aucun jeu sur ce compte",
    noFamilyGames: "Aucun autre jeu dans la famille",
  },

  family: {
    title: "Jeux de la famille",
    loading: "Chargement de la famille…",
    invite:
      "Connectez-vous à Steam pour voir les jeux partagés en famille. Tout se passe sur le site de Steam, avec votre mot de passe ou le QR code à scanner dans l'app mobile. La connexion reste sur ce PC.",
    logIn: "Se connecter à Steam",
  },

  game: {
    chosenGrid: "Jaquette choisie",
    apply: (count) => (count > 1 ? `Appliquer ${count} images` : "Appliquer dans Steam"),
    inSteam: "Appliqué dans Steam",
    preview: "Aperçu",
    pending: (slots) => `Pas encore dans Steam : ${slots.join(", ")}.`,
    applying: "Application…",
    applied: "Appliqué. Redémarrez Steam pour voir le résultat.",
    download: "Télécharger",
    downloading: "Enregistrement…",
    downloaded: (folder) => `Enregistré dans [${folder}](folder:saved)`,
    restore: "Remettre les images d'avant",
    restored: "Images d'avant remises. Redémarrez Steam pour les voir.",
    chooseFirst: "Choisissez d'abord une image",
  },

  images: {
    import: "Importer",
    importHelp: "Image de ce PC (PNG, JPEG, WebP)",
    unchoose: "Désélectionner",
    types: "Type d'image",
    none: "Aucune image avec ces filtres",
    noIcon: "Steam n'a pas d'icône pour ce jeu",
    nsfwOnly: "NSFW uniquement",
    animated: "Images animées",
    list: "Images proposées",
    size: "Taille des images",
    small: "Petites images",
    large: "Grandes images",
    display: "Filtres",
    displayHelp: "Filtres et tri",
    noAnimated: "Sans images animées",
    style: "Style",
    styles: {
      alternate: "Alternatif",
      white_logo: "Logo blanc",
      no_logo: "Sans logo",
      blurred: "Flou",
      material: "Minimaliste",
      official: "Officiel",
      white: "Blanc",
      black: "Noir",
      custom: "Personnalisé",
    },
    coversOnly: "Jaquettes seulement",
    logosOnly: "Logos seulement",
    sort: "Trier par",
    sorts: { site: "Ordre de SteamGridDB", newest: "Plus récentes", largest: "Plus grandes" },
    removeFilter: (filter) => `Retirer le filtre : ${filter}`,
    current: "Dans Steam",
    chosen: "Choisie",
    remove: (slot) => `Retirer de Steam : ${slot}`,
    keepCurrent: "Garder l'image actuelle",
    image: (number, author) => `Image ${number}${author ? `, par ${author}` : ""}`,
    by: (author, size) => `Par ${author}, ${size}`,
    byAuthor: (author) => `Voir les images par ${author}`,
    author: (author) => `Par ${author}`,
    allAuthors: "Revoir tous les auteurs",
    authorCount: (count) => (count === 1 ? "1 image pour ce jeu" : `${count} images pour ce jeu`),
    authorSearch: "Recherche de ses autres images…",
    authorFailed: "Certaines images n'ont pas pu être chargées",
    isAnimated: "Animée",
    enlarge: "Agrandir",
    enlargeImage: (number) => `Agrandir l'image ${number}`,
    loading: "Chargement des images…",
    empty: "Rien sur SteamGridDB avec ces filtres",
    more: "Afficher plus d'images",
  },

  import: {
    title: "Importer une image",
    where: "Où la mettre ?",
    suggested: "Détecté",
    crop: "Rogner",
    frame: "Cadre : flèches pour déplacer, + et − pour la taille",
    size: "Taille du cadre",
    right: "Déjà au bon format",
    free: "Un logo garde sa forme",
    wrong: "Pas au bon format : Steam risque de la couper ou de l'étirer.",
    animated: "Une image animée ne peut pas être rognée. Steam risque de la couper ou de l'étirer.",
    result: (width, height) => `${width} × ${height}`,
    small: "Trop petite, elle risque d'être floue",
    use: "Utiliser",
    edit: "Modifier l'image",
  },

  viewer: {
    title: "Image en grand",
    position: (number, total) => `Image ${number} sur ${total}`,
    loading: "Chargement…",
    failed: "Impossible de charger l'image",
    previous: "Image précédente",
    next: "Image suivante",
    more: "Charger plus",
    choose: "Choisir",
    chosen: "Déjà choisie",
  },

  connection: {
    title: "Compte et clés",
    accounts: "Comptes sur ce PC",
    account: "Compte Steam",
    accountHint: "Adresse du profil ou SteamID64",
    steamKey: "Clé Steam",
    steamKeyHelp: "À créer sur [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey)",
    gridKey: "Clé SteamGridDB",
    gridKeyHelp: "À créer sur [steamgriddb.com, dans Préférences puis API](https://www.steamgriddb.com/profile/preferences/api)",
    saved: "Enregistrée",
    newKey: "Nouvelle clé",
    pasteKey: "Votre clé",
    intro: "Les deux clés sont gratuites. Le ? montre comment les avoir.",
    change: "Changer",
    howTo: "Comment l'obtenir",
    steamKeyUse: "Sert à lister vos jeux",
    gridKeyUse: "Sert à chercher les images sur [SteamGridDB](https://www.steamgriddb.com/)",
    accountDetail: (games, family) =>
      `${games > 1 ? `${games} jeux` : `${games} jeu`}${family ? `, plus ${family} en famille` : ""}`,
    showKey: "Afficher la clé",
    hideKey: "Masquer la clé",
    checking: "Vérification…",
    show: "Afficher mes jeux",
    save: "Enregistrer",
    privacy: "Les clés restent sur ce PC, dans le Gestionnaire d'identification de Windows.",
  },

  preferences: {
    language: "Langue",
    images: "Mes images dans Steam",
    keep: "Se souvenir de mes images",
    keepHelp: "SkinGrid garde une copie de vos images et remet à l'ouverture celles que Steam a perdues.",
    found: (count, games) =>
      `${count > 1 ? `${count} images` : "1 image"} sur ${games > 1 ? `${games} jeux` : "1 jeu"}, dans le [dossier de Steam](folder:steam)`,
    imageOf: (slot, game) => `${slot} de ${game}`,
    unknownGame: "Ce jeu n'est pas dans vos listes",
    noImages: "Aucune image pour l'instant",
    close: "Fermer",
    tour: "Visite guidée",
    tourTime: "1 minute",
    startTour: "Lancer",
    connection: "Compte et clés",
    unsaved: "Modifications non enregistrées",
    discard: "Fermer sans enregistrer",
    stay: "Rester",
  },

  removal: {
    open: "Retirer",
    removing: "Retrait…",
    explain: "Remet l'image d'origine de Steam",
    all: (count) => `Les ${count} images`,
    undo: "Annuler",
    message: ({ removed, failed, game, slots = [] }) =>
      [
        removed &&
          (game && !failed
            ? `${game} : ${slots.map((slot) => fr.slots[slot]).join(", ")}, ${removed > 1 ? "images retirées" : "image retirée"} de Steam.`
            : `${removed > 1 ? `${removed} images retirées` : "1 image retirée"} de Steam.`),
        removed && "Redémarrez Steam pour voir le changement.",
        failed &&
          `Impossible de retirer ${failed > 1 ? `${failed} images` : "1 image"}. Fermez Steam et réessayez.`,
        !removed && !failed && "Rien à retirer.",
      ]
        .filter(Boolean)
        .join(" "),
  },

  quit: {
    title: "Quitter SkinGrid ?",
    images: (count, games) =>
      `${count > 1 ? `${count} images choisies ne sont` : "1 image choisie n'est"} pas encore dans Steam${gameList(games)}.`,
    importing: "L'import en cours sera perdu.",
    settings: "Le compte ou les clés ne sont pas enregistrés.",
    stay: "Rester",
    leave: "Quitter",
  },

  reset: {
    open: "Retirer toutes mes images",
    onlyNonSteam: "Jeux ajoutés à la main dans Steam : pas d'image d'origine à remettre.",
    title: (count) => (count > 1 ? `Retirer ${count} images de Steam ?` : "Retirer 1 image de Steam ?"),
    explain: (games) =>
      `${games > 1 ? `${games} jeux retrouveront leurs images` : "1 jeu retrouvera ses images"} d'origine.`,
    fromElsewhere: (count) =>
      count > 1 ? `Dont ${count} qui ne viennent pas de SkinGrid.` : "Dont 1 qui ne vient pas de SkinGrid.",
    nonSteam: (count) =>
      count > 1
        ? `${count} images de jeux ajoutés à la main ne seront pas retirées.`
        : "1 image d'un jeu ajouté à la main ne sera pas retirée.",
    undo: "Annulable tant que SkinGrid est ouvert. Après, les images sont effacées définitivement.",
    confirm: (count) => (count > 1 ? `Retirer ${count} images` : "Retirer 1 image"),
  },

  guide: {
    finish: "J'ai ma clé",
    replay: "Rejouer",
    steam: {
      title: "Obtenir une clé Steam",
      steps: [
        [
          "Ouvrez la page des clés",
          "Allez sur [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) et connectez-vous avec le compte Steam qui a vos jeux.",
        ],
        [
          "Remplissez le formulaire",
          "Nom de domaine : localhost. Acceptez les conditions et validez. Si Steam refuse, le compte est peut-être limité : il faut y avoir dépensé au moins 5 $.",
        ],
        [
          "Confirmez sur votre téléphone",
          "Acceptez la demande dans l'app Steam. Steam Guard doit être activé sur le téléphone.",
        ],
        ["Copiez la clé", "C'est une suite de 32 lettres et chiffres. Copiez-la en entier et ne la donnez à personne."],
        ["Collez-la dans SkinGrid", "Dans le champ Clé Steam. SkinGrid vérifie qu'elle marche."],
      ],
    },
    grid: {
      title: "Obtenir une clé SteamGridDB",
      steps: [
        [
          "Connectez-vous à SteamGridDB",
          "Allez sur [steamgriddb.com](https://www.steamgriddb.com/) et connectez-vous avec votre compte Steam. C'est gratuit.",
        ],
        [
          "Créez une clé",
          "Ouvrez [Préférences, puis API](https://www.steamgriddb.com/profile/preferences/api) et créez une clé s'il n'y en a pas.",
        ],
        ["Copiez la clé", "Copiez-la en entier et ne la donnez à personne."],
        [
          "Collez-la dans SkinGrid",
          "Dans le champ Clé SteamGridDB. SkinGrid vérifie qu'elle marche.",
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

  lostIcons: {
    message: (count, games) =>
      `Steam a remis ${count > 1 ? `${count} icônes` : "1 icône"} d'origine${games.length ? ` : ${games.join(", ")}` : ""}.`,
    leave: "Laisser",
    putBack: (count) => (count > 1 ? "Remettre mes icônes" : "Remettre mon icône"),
  },

  putBack: {
    message: (count, games) =>
      `${count > 1 ? `Steam avait perdu ${count} images, SkinGrid les a remises` : "Steam avait perdu 1 image, SkinGrid l'a remise"}${games.length ? ` : ${games.join(", ")}` : ""}.`,
    remove: "Retirer de Steam",
    keep: "Garder",
    failed: (reason) => `Impossible de garder une copie de vos images. ${reason}`,
  },

  update: {
    title: "Version",
    available: (version) => `Version ${version} disponible`,
    download: "Voir la nouvelle version",
    later: "Plus tard",
    check: "Chercher une mise à jour",
    checking: "Recherche…",
    upToDate: (time) => `à jour (vérifié à ${time})`,
    latest: "SkinGrid est à jour",
    failed: "Échec de la recherche.",
    help: "Remplacez l'ancien SkinGrid.exe par le nouveau. Réglages et clés sont conservés.",
  },

  tour: {
    welcome: "Bienvenue !",
    offer: "Visite rapide de l'app, 1 minute. Elle reste disponible dans les réglages.",
    start: "Commencer",
    skip: "Non merci",
    stop: "Passer",
    back: "Retour",
    next: "Suivant",
    finish: "Terminer",
    step: (number, total) => `${number} sur ${total}`,
    steps: {
      library: ["Vos jeux", "Cliquez sur un jeu pour voir ses images. La barre à droite règle la largeur de la liste."],
      source: ["Famille", "Les jeux partagés par votre famille Steam."],
      slots: [
        "Types d'images",
        "Jaquette : dans la bibliothèque. Jaquette large : dans les jeux récents. Bannière : en haut de la page du jeu, avec le logo par-dessus. Icône : dans la liste des jeux.",
      ],
      import: ["Importer", "Prend une image de votre PC, à rogner si besoin."],
      filters: ["Filtres et taille", "Styles, NSFW, images animées et ordre d'affichage. À côté, la taille des images."],
      results: ["Choisir une image", "Un clic pour la choisir, la loupe pour l'agrandir."],
      actions: ["Appliquer", "Met vos images dans Steam. Retirer remet celles d'origine. S'il faut redémarrer Steam, un bouton apparaît ici."],
      settings: ["Réglages", "Vos images dans Steam, vos clés et la langue."],
    },
  },

  errors: {
    missing_key: "Il manque la clé Steam.",
    invalid_key: "Clé refusée par Steam. Vérifiez qu'elle est complète.",
    missing_grid_key: "Ajoutez votre clé SteamGridDB dans les réglages pour voir les images.",
    invalid_grid_key: "Clé refusée par SteamGridDB. Vérifiez-la dans les réglages.",
    invalid_steam_id: "Compte non reconnu. Collez l'adresse du profil ou le SteamID64.",
    profile_not_found: "Aucun profil Steam à ce nom.",
    private_library: "Liste de jeux privée. Utilisez la clé de ce compte, ou rendez les détails de jeu publics dans Steam.",
    login_required: "Connectez-vous à Steam pour voir les jeux de votre famille.",
    login_cancelled: "Connexion annulée.",
    family_refused: "Connecté, mais Steam refuse de donner la liste de la famille.",
    wrong_account: "Ce n'est pas le même compte que dans les réglages.",
    no_family: "Ce compte n'est pas dans une famille Steam.",
    steam_not_found: "Steam introuvable sur ce PC.",
    account_not_on_computer: "Ce compte n'a jamais été utilisé sur ce PC. Connectez-le d'abord dans Steam.",
    game_running: "Un jeu est lancé. Quittez-le avant de redémarrer Steam.",
    steam_still_open: "Steam ne s'est pas fermé. Fermez-le à la main et réessayez.",
    no_icon: "Steam n'a pas d'icône pour ce jeu.",
    unknown_image: "Image illisible. Il faut un PNG, JPEG ou WebP.",
    rate_limited: "Trop de requêtes. Réessayez dans quelques minutes.",
    timeout: "Le serveur ne répond pas. Réessayez plus tard.",
    bad_response: "Réponse inattendue du serveur. Réessayez plus tard.",
  },
  serverError: (code) => `Erreur ${code} du serveur. Réessayez plus tard.`,
  networkError: (cause) => `Connexion au serveur impossible (${cause}).`,
  storageError: (cause) => `Enregistrement impossible (${cause}).`,
  unknownError: (cause) => `Erreur : ${cause}`,
};
