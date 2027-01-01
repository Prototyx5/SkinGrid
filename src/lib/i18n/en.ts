import type { Removal, Slot } from "../api";

/** Quelques noms de jeux entre parenthèses, sans noyer la phrase. */
export const gameList = (games: string[]) =>
  games.length ? ` (${games.slice(0, 3).join(", ")}${games.length > 3 ? "…" : ""})` : "";

/** Textes de référence : le français doit fournir exactement les mêmes clés. */
export const en = {
  retry: "Try again",
  close: "Close",
  cancel: "Cancel",
  settings: "Settings",
  version: (version: string) => `Version ${version}`,
  loadingLibrary: "Loading your games…",

  linkFailed: (target: string) => ` Couldn't open ${target}.`,

  slots: { portrait: "Cover", landscape: "Wide cover", hero: "Banner", logo: "Logo", icon: "Icon" },
  slotHelp: {
    portrait: "Vertical image in the library (“grid” on SteamGridDB)",
    landscape: "Wide image of recent games (“horizontal grid” on SteamGridDB)",
    hero: "Big image at the top of the game page (“hero” on SteamGridDB)",
    logo: "Name of the game, over the banner (“logo” on SteamGridDB)",
    icon: "Small image in the list of games (“icon” on SteamGridDB). Steam may replace it: SkinGrid then offers to put it back.",
  },

  header: {
    search: "Search for a game",
    library: "Library",
    mine: "My games",
    family: "Family",
    refresh: "Refresh",
    refreshing: "Refreshing…",
  },

  library: {
    collapse: "Collapse",
    expand: "Expand",
    logOut: "Sign out",
    filtered: "Filtered",
    resize: "Drag to resize, double-click to reset",
    onlyCovered: "With SteamGridDB images",
    toCheck: (count: string) => `${count} left to check…`,
    changes: "Show",
    all: "All games",
    unchanged: "Not customized yet",
    without: {
      portrait: "No custom cover",
      landscape: "No custom wide cover",
      hero: "No custom banner",
      logo: "No custom logo",
      icon: "No custom icon",
    },
    searching: "Looking for games with images…",
    noMatch: "No games found",
    clearFilters: "Show all",
    pending: "Not applied yet",
    noGames: "No games on this account",
    noFamilyGames: "No other games in the family",
  },

  family: {
    title: "Family games",
    loading: "Loading your family's games…",
    invite:
      "Sign in to Steam to see the games your family shares. It all happens on Steam's website, with your password or the QR code to scan in the mobile app. The session stays on this PC.",
    logIn: "Sign in to Steam",
  },

  game: {
    chosenGrid: "Chosen cover",
    apply: (count: number) => (count > 1 ? `Apply ${count} images` : "Apply in Steam"),
    inSteam: "Applied in Steam",
    preview: "Preview",
    pending: (slots: string[]) => `Not in Steam yet: ${slots.join(", ")}.`,
    applying: "Applying…",
    applied: "Applied. Restart Steam to see it.",
    download: "Download",
    downloading: "Downloading…",
    downloaded: (folder: string) => `Saved in [${folder}](folder:saved)`,
    restore: "Put back the previous images",
    restored: "Previous images are back. Restart Steam to see them.",
    chooseFirst: "Choose an image first",
  },

  images: {
    import: "Import",
    importHelp: "Image from this PC (PNG, JPEG, WebP)",
    unchoose: "Deselect",
    types: "Image type",
    none: "No images with these filters",
    noIcon: "Steam has no icon for this game",
    nsfwOnly: "NSFW only",
    animated: "Animated images",
    list: "Available images",
    size: "Image size",
    small: "Small images",
    large: "Large images",
    display: "Filters",
    displayHelp: "Filters and sort order",
    noAnimated: "No animated images",
    style: "Style",
    styles: {
      alternate: "Alternate",
      white_logo: "White logo",
      no_logo: "No logo",
      blurred: "Blurred",
      material: "Minimal",
      official: "Official",
      white: "White",
      black: "Black",
      custom: "Custom",
    },
    coversOnly: "Covers only",
    logosOnly: "Logos only",
    sort: "Sort by",
    sorts: { site: "SteamGridDB order", newest: "Newest first", largest: "Largest first" },
    removeFilter: (filter: string) => `Remove filter: ${filter}`,
    current: "In Steam",
    chosen: "Chosen",
    remove: (slot: string) => `Remove from Steam: ${slot}`,
    keepCurrent: "Keep the current image",
    image: (number: number, author?: string | null) => `Image ${number}${author ? `, by ${author}` : ""}`,
    by: (author: string, size: string) => `By ${author}, ${size}`,
    byAuthor: (author: string) => `See images by ${author}`,
    author: (author: string) => `By ${author}`,
    allAuthors: "Show all authors",
    authorCount: (count: number) => (count === 1 ? "1 image for this game" : `${count} images for this game`),
    authorSearch: "Looking for more of their images…",
    authorFailed: "Some images couldn't be loaded",
    isAnimated: "Animated",
    enlarge: "Enlarge",
    enlargeImage: (number: number) => `Enlarge image ${number}`,
    loading: "Loading images…",
    empty: "Nothing on SteamGridDB with these filters",
    more: "Show more images",
  },

  import: {
    title: "Import an image",
    where: "Where should it go?",
    suggested: "Detected",
    crop: "Crop",
    frame: "Frame: arrow keys to move, + and − to resize",
    size: "Frame size",
    right: "Already the right shape",
    free: "A logo keeps its shape",
    wrong: "Wrong shape: Steam may cut or stretch it.",
    animated: "Animated images can't be cropped. Steam may cut or stretch it.",
    result: (width: number, height: number) => `${width} × ${height}`,
    small: "Too small, it may look blurry",
    use: "Use",
    edit: "Edit image",
  },

  viewer: {
    title: "Enlarged image",
    position: (number: number, total: number) => `Image ${number} of ${total}`,
    loading: "Loading…",
    failed: "Couldn't load the image",
    previous: "Previous image",
    next: "Next image",
    more: "Load more",
    choose: "Choose",
    chosen: "Already chosen",
  },

  connection: {
    title: "Account and keys",
    accounts: "Accounts on this PC",
    account: "Steam account",
    accountHint: "Profile address or SteamID64",
    steamKey: "Steam key",
    steamKeyHelp: "Create one at [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey)",
    gridKey: "SteamGridDB key",
    gridKeyHelp: "Create one on [steamgriddb.com, under Preferences, then API](https://www.steamgriddb.com/profile/preferences/api)",
    saved: "Saved",
    newKey: "New key",
    pasteKey: "Your key",
    intro: "Both keys are free. The ? shows how to get them.",
    change: "Change",
    howTo: "How to get it",
    steamKeyUse: "Used to list your games",
    gridKeyUse: "Used to find images on [SteamGridDB](https://www.steamgriddb.com/)",
    accountDetail: (games: number, family?: number) =>
      `${games === 1 ? "1 game" : `${games} games`}${family ? `, plus ${family} from your family` : ""}`,
    showKey: "Show the key",
    hideKey: "Hide the key",
    checking: "Checking…",
    show: "Show my games",
    save: "Save",
    privacy: "Keys stay on this PC, in Windows Credential Manager.",
  },

  preferences: {
    language: "Language",
    images: "My images in Steam",
    keep: "Remember my images",
    keepHelp: "SkinGrid keeps a copy of your images and, when it opens, puts back the ones Steam lost.",
    found: (count: number, games: number) =>
      `${count === 1 ? "1 image" : `${count} images`} on ${games === 1 ? "1 game" : `${games} games`}, in the [Steam folder](folder:steam)`,
    imageOf: (slot: string, game: string) => `${slot} of ${game}`,
    unknownGame: "This game isn't in your lists",
    noImages: "No images yet",
    close: "Close",
    tour: "Guided tour",
    tourTime: "1 minute",
    startTour: "Start",
    connection: "Account and keys",
    unsaved: "Unsaved changes",
    discard: "Close without saving",
    stay: "Stay",
  },

  removal: {
    open: "Remove",
    removing: "Removing…",
    explain: "Brings back Steam's original image",
    all: (count: number) => `All ${count} images`,
    undo: "Undo",
    message: ({ removed, failed, game, slots = [] }: Removal & { game?: string; slots?: Slot[] }): string =>
      [
        removed &&
          (game && !failed
            ? `${game}: ${slots.map((slot) => en.slots[slot]).join(", ")} removed from Steam.`
            : `${removed === 1 ? "1 image" : `${removed} images`} removed from Steam.`),
        removed && "Restart Steam to see the change.",
        failed && `Couldn't remove ${failed === 1 ? "1 image" : `${failed} images`}. Close Steam and try again.`,
        !removed && !failed && "Nothing to remove.",
      ]
        .filter(Boolean)
        .join(" "),
  },

  quit: {
    title: "Quit SkinGrid?",
    images: (count: number, games: string[]) =>
      `${count === 1 ? "1 chosen image isn't" : `${count} chosen images aren't`} in Steam yet${gameList(games)}.`,
    importing: "The import in progress will be lost.",
    settings: "The account or keys aren't saved.",
    stay: "Stay",
    leave: "Quit",
  },

  reset: {
    open: "Remove all my images",
    onlyNonSteam: "Games added to Steam by hand: no original image to put back.",
    title: (count: number) => `Remove ${count === 1 ? "1 image" : `${count} images`} from Steam?`,
    explain: (games: number) =>
      `${games === 1 ? "1 game goes back to its" : `${games} games go back to their`} original images.`,
    fromElsewhere: (count: number) =>
      count === 1 ? "Including 1 that isn't from SkinGrid." : `Including ${count} that aren't from SkinGrid.`,
    nonSteam: (count: number) =>
      count === 1
        ? "1 image of a game added by hand won't be removed."
        : `${count} images of games added by hand won't be removed.`,
    undo: "You can undo this while SkinGrid is open. After that, the images are deleted for good.",
    confirm: (count: number) => `Remove ${count === 1 ? "1 image" : `${count} images`}`,
  },

  guide: {
    finish: "I have my key",
    replay: "Replay",
    steam: {
      title: "Get a Steam key",
      steps: [
        [
          "Open the key page",
          "Go to [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) and sign in with the Steam account that has your games.",
        ],
        [
          "Fill in the form",
          "Domain name: localhost. Accept the terms and register. If Steam says no, the account may be limited: it needs at least $5 of purchases.",
        ],
        [
          "Confirm on your phone",
          "Accept the request in the Steam app. Steam Guard must be on.",
        ],
        ["Copy the key", "It's 32 letters and digits. Copy all of it and don't give it to anyone."],
        ["Paste it in SkinGrid", "In the Steam key field. SkinGrid checks that it works."],
      ],
    },
    grid: {
      title: "Get a SteamGridDB key",
      steps: [
        [
          "Sign in to SteamGridDB",
          "Go to [steamgriddb.com](https://www.steamgriddb.com/) and sign in with your Steam account. It's free.",
        ],
        [
          "Create a key",
          "Open [Preferences, then API](https://www.steamgriddb.com/profile/preferences/api) and create a key if there isn't one.",
        ],
        ["Copy the key", "Copy all of it and don't give it to anyone."],
        ["Paste it in SkinGrid", "In the SteamGridDB key field. SkinGrid checks that it works."],
      ],
    },
    scene: {
      signIn: "Sign in with Steam",
      signedIn: "Signed in",
      domain: "Domain name",
      terms: "I accept the terms",
      register: "Register",
      newKey: "New key",
      confirm: "Confirm",
      create: "Create a key",
      copied: "Copied",
      steamKey: "Steam key",
      gridKey: "SteamGridDB key",
    },
  },

  restart: {
    action: "Restart Steam",
    busy: "Restarting Steam…",
    done: "Steam is restarting",
  },

  lostIcons: {
    message: (count: number, games: string[]) =>
      `Steam put back ${count > 1 ? `${count} original icons` : "1 original icon"}${games.length ? `: ${games.join(", ")}` : ""}.`,
    leave: "Leave",
    putBack: (count: number): string => (count > 1 ? "Use my icons again" : "Use my icon again"),
  },

  putBack: {
    message: (count: number, games: string[]) =>
      `Steam had lost ${count === 1 ? "1 image, SkinGrid put it back" : `${count} images, SkinGrid put them back`}${games.length ? `: ${games.join(", ")}` : ""}.`,
    remove: "Remove from Steam",
    keep: "Keep",
    failed: (reason: string) => `Couldn't keep a copy of your images. ${reason}`,
  },

  update: {
    title: "Version",
    available: (version: string) => `Version ${version} available`,
    download: "See the new version",
    later: "Later",
    check: "Check for updates",
    checking: "Checking…",
    upToDate: (time: string) => `up to date (checked at ${time})`,
    latest: "SkinGrid is up to date",
    failed: "Check failed.",
    help: "Replace the old SkinGrid.exe with the new one. Settings and keys are kept.",
  },

  tour: {
    welcome: "Welcome!",
    offer: "Quick tour of the app, 1 minute. It stays available in the settings.",
    start: "Start",
    skip: "No thanks",
    stop: "Skip",
    back: "Back",
    next: "Next",
    finish: "Done",
    step: (number: number, total: number) => `${number} of ${total}`,
    steps: {
      library: ["Your games", "Click a game to see its images. The bar on the right sets the width of the list."],
      source: ["Family", "The games your Steam family shares."],
      slots: [
        "Image types",
        "Cover: in the library. Wide cover: in recent games. Banner: at the top of the game page, with the logo over it. Icon: in the list of games.",
      ],
      import: ["Import", "Takes an image from your PC, cropped if needed."],
      filters: ["Filters and size", "Styles, NSFW, animated images and sort order. Next to it, the image size."],
      results: ["Choose an image", "Click to choose it, magnifying glass to enlarge it."],
      actions: ["Apply", "Puts your images in Steam. Remove brings back the original ones. If Steam needs a restart, a button appears here."],
      settings: ["Settings", "Your images in Steam, your keys and the language."],
    } satisfies Record<string, [title: string, text: string]>,
  },

  errors: {
    missing_key: "The Steam key is missing.",
    invalid_key: "Key rejected by Steam. Check that it's complete.",
    missing_grid_key: "Add your SteamGridDB key in the settings to see images.",
    invalid_grid_key: "Key rejected by SteamGridDB. Check it in the settings.",
    invalid_steam_id: "Account not recognized. Paste the profile address or the SteamID64.",
    profile_not_found: "No Steam profile with this name.",
    private_library: "Private game list. Use this account's key, or make game details public in Steam.",
    login_required: "Sign in to Steam to see your family's games.",
    login_cancelled: "Sign-in cancelled.",
    family_refused: "Signed in, but Steam won't give the family list.",
    wrong_account: "This isn't the same account as in the settings.",
    no_family: "This account isn't in a Steam family.",
    steam_not_found: "Steam not found on this PC.",
    account_not_on_computer: "This account has never been used on this PC. Sign in with it in Steam first.",
    game_running: "A game is running. Quit it before restarting Steam.",
    steam_still_open: "Steam didn't close. Close it yourself and try again.",
    no_icon: "Steam has no icon for this game.",
    unknown_image: "Unreadable image. It must be a PNG, JPEG or WebP.",
    rate_limited: "Too many requests. Try again in a few minutes.",
    timeout: "The server isn't responding. Try again later.",
    bad_response: "Unexpected answer from the server. Try again later.",
  } as Record<string, string>,
  serverError: (code: string) => `Server error ${code}. Try again later.`,
  networkError: (cause: string) => `Couldn't reach the server (${cause}).`,
  storageError: (cause: string) => `Couldn't save the files (${cause}).`,
  unknownError: (cause: string) => `Error: ${cause}`,
};
