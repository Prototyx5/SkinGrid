import type { Removal, Slot } from "../api";

/** Textes de référence : le français doit fournir exactement les mêmes clés. */
export const en = {
  retry: "Try again",
  close: "Close",
  cancel: "Cancel",
  settings: "Settings",
  version: (version: string) => `Version ${version}`,
  loadingLibrary: "Loading your library…",

  linkFailed: (target: string) => ` Couldn't open ${target}.`,

  slots: { portrait: "Cover", landscape: "Wide cover", hero: "Banner" },
  slotHelp: {
    portrait: "The vertical image in the library. SteamGridDB calls it a grid.",
    landscape: "The horizontal image of recent games. SteamGridDB calls it a horizontal grid.",
    hero: "The big image at the top of the game's page. SteamGridDB calls it a hero.",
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
    resize: "Drag to resize the list. Double-click to reset it.",
    onlyCovered: "With SteamGridDB images",
    toCheck: (count: string) => `${count} left to check…`,
    changes: "Show",
    all: "All games",
    unchanged: "Not customized yet",
    without: { portrait: "No custom cover", landscape: "No custom wide cover", hero: "No custom banner" },
    searching: "Looking for games that have images…",
    noMatch: "No games found",
    clearFilters: "Clear search and filters",
    pending: "Image chosen, not applied yet",
    noGames: "This account doesn't own any games.",
    noFamilyGames: "Your family doesn't share any other games.",
  },

  family: {
    title: "Your family's games",
    loading: "Loading your family's games…",
    invite:
      "Sign in to Steam to see the games your family shares. You sign in on Steam's own website, and the session stays on this computer. To skip typing your password, scan the QR code on Steam's page with the Steam app on your phone.",
    logIn: "Sign in to Steam",
  },

  game: {
    chosenGrid: "Chosen cover",
    apply: (count: number) => (count > 1 ? `Apply ${count} images` : "Apply in Steam"),
    inSteam: "Applied in Steam",
    preview: "Preview",
    pending: (slots: string[]) => `Not in Steam yet: ${slots.join(", ")}.`,
    applying: "Applying…",
    applied: "Applied. Steam shows it after a restart.",
    download: "Download",
    downloading: "Downloading…",
    downloaded: (folder: string) => `Saved in [${folder}](folder:saved)`,
    restore: "Put back my previous images",
    restored: "The previous images are back. Steam shows them after a restart.",
    chooseFirst: "Choose an image below, then apply it in Steam.",
  },

  images: {
    import: "Import",
    importHelp: "Choose a PNG, JPEG or WebP image on this computer",
    unchoose: "Stop choosing this image",
    types: "Image type",
    none: "No images with these filters",
    nsfwOnly: "NSFW only",
    animated: "Animated images",
    list: "Available images",
    size: "Image size",
    small: "Small images",
    large: "Large images",
    display: "Filters",
    noAnimated: "No animated images",
    removeFilter: (filter: string) => `Remove filter: ${filter}`,
    current: "In Steam",
    chosen: "Chosen",
    remove: (slot: string) => `Remove from Steam: ${slot}`,
    keepCurrent: "Keep the image that is in Steam now",
    image: (number: number, author?: string | null) => `Image ${number}${author ? `, by ${author}` : ""}`,
    by: (author: string, size: string) => `By ${author}, ${size}`,
    isAnimated: "Animated",
    enlarge: "Enlarge",
    enlargeImage: (number: number) => `Enlarge image ${number}`,
    loading: "Loading images…",
    empty: "SteamGridDB has no images for this game with these filters. You can import one from this computer.",
    more: "Show more images",
  },

  import: {
    title: "Import an image",
    detected: (slot: string, sure: boolean) => `From its shape, ${sure ? "this is" : "this is closest to"} a ${slot}. You can put it somewhere else.`,
    suggested: "Detected",
    crop: "Crop to this shape",
    frame: "Part to keep. Move it with the arrow keys, and change its size with + and −.",
    size: "Size of the part to keep",
    howTo: "Move the frame, or pull its corners.",
    right: "The image already has the right shape.",
    wrong: "The image doesn't have this shape. Steam may cut or stretch it.",
    animated: "This image is animated: cropping would freeze it. It stays whole, and Steam may cut or stretch it.",
    result: (width: number, height: number) => `Result: ${width} × ${height}`,
    small: "It may look blurry in Steam.",
    use: "Use this image",
    edit: "Move or crop this image",
  },

  viewer: {
    title: "Enlarged image",
    position: (number: number, total: number) => `Image ${number} of ${total}`,
    loading: "Loading…",
    failed: "This image won't load.",
    previous: "Previous image",
    next: "Next image",
    author: (name: string) => `, by ${name}`,
    choose: "Choose this image",
    chosen: "Already chosen",
  },

  connection: {
    title: "Connect your library",
    accounts: "Accounts found on this computer",
    account: "Steam account",
    accountHint: "Profile address or SteamID64",
    steamKey: "Steam key",
    steamKeyHelp: "Create one at [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey)",
    gridKey: "SteamGridDB key",
    gridKeyHelp: "Create one on [steamgriddb.com, under Preferences, then API](https://www.steamgriddb.com/profile/preferences/api). You need it to choose images.",
    saved: "Saved",
    newKey: "New key",
    pasteKey: "Paste your key",
    intro: "You need your account and two free keys. The ? button shows how to get each one.",
    change: "Change",
    howTo: "How to get it",
    steamKeyUse: "It is used to read your list of games, and stays on this computer.",
    gridKeyUse: "It is used to find images, provided by [SteamGridDB](https://www.steamgriddb.com/), and stays on this computer.",
    accountDetail: (found: boolean, games: number, family?: number) =>
      `${found ? "Found on this computer. " : ""}${games === 1 ? "1 game" : `${games} games`}${family ? `, and ${family} from your family` : ""}.`,
    showKey: "Show the key",
    hideKey: "Hide the key",
    checking: "Checking…",
    show: "Show my games",
    save: "Save",
    privacy: "Your keys stay on this computer, in Windows Credential Manager.",
  },

  preferences: {
    language: "Language",
    images: "My images in Steam",
    keep: "Remember my images",
    keepHelp:
      "The app keeps a copy of your custom images. If Steam loses one, the app puts it back the next time you open it.",
    found: (count: number, games: number) =>
      `${count === 1 ? "1 image" : `${count} images`} on ${games === 1 ? "1 game" : `${games} games`}, in the [Steam folder](folder:steam). Click an image to open its game.`,
    imageOf: (slot: string, game: string) => `${slot} of ${game}`,
    unknownGame: "This game isn't in your lists",
    noImages: "No images yet. The ones you apply to your games will show up here.",
    close: "Close settings",
    tour: "Guided tour",
    tourTime: "Takes about 1 minute",
    startTour: "Start the tour",
    connection: "Account and keys",
    unsaved: "Your changes aren't saved.",
    discard: "Close without saving",
    stay: "Keep editing",
  },

  removal: {
    open: "Remove",
    removing: "Removing…",
    explain: "The game goes back to Steam's original image. You can undo this.",
    all: (count: number) => `All ${count} images`,
    undo: "Undo removal",
    message: ({ removed, failed, game, slots = [] }: Removal & { game?: string; slots?: Slot[] }): string =>
      [
        removed &&
          (game && !failed
            ? `${game}: ${slots.map((slot) => en.slots[slot]).join(", ")} removed from Steam.`
            : `${removed === 1 ? "1 image" : `${removed} images`} removed from Steam.`),
        removed && "Steam may still show them until it restarts.",
        failed && `${failed === 1 ? "1 image" : `${failed} images`} couldn't be removed. Close Steam, then try again.`,
        !removed && !failed && "There was nothing left to remove.",
      ]
        .filter(Boolean)
        .join(" "),
  },

  reset: {
    open: "Remove all my images",
    onlyNonSteam: "These games were added to Steam by hand and have no original image, so there is nothing to go back to.",
    title: (count: number) => `Remove ${count === 1 ? "1 image" : `${count} images`} from Steam?`,
    explain: (games: number) =>
      `${games === 1 ? "1 game goes back to its" : `${games} games go back to their`} original images. This will be removed:`,
    fromElsewhere: (count: number) =>
      `${count === 1 ? "1 of these images wasn't" : `${count} of these images weren't`} added by SkinGrid, but by another tool or by hand.`,
    nonSteam: (count: number) =>
      `${count === 1 ? "1 image stays in place: its game was added to Steam by hand and has" : `${count} images stay in place: their games were added to Steam by hand and have`} no original image.`,
    undo: "You can undo this as long as SkinGrid stays open. After that, the images are deleted for good.",
    confirm: (count: number) => `Remove ${count === 1 ? "1 image" : `${count} images`}`,
  },

  guide: {
    finish: "I have my key",
    pause: "Pause the animation",
    play: "Play the animation",
    steam: {
      title: "Get your Steam key",
      steps: [
        [
          "Open the key page",
          "Go to [steamcommunity.com/dev/apikey](https://steamcommunity.com/dev/apikey) and sign in with the Steam account that owns your library.",
        ],
        [
          "Fill in the form",
          "For the domain name, just type localhost. Accept the terms, then register. If Steam denies access, your account may be limited: it needs at least $5 of purchases.",
        ],
        [
          "Confirm on your phone",
          "Steam asks you to confirm in its mobile app, so Steam Guard must be turned on on your phone.",
        ],
        ["Copy the key", "The page shows a series of 32 letters and digits. Copy all of it, and don't share it with anyone."],
        ["Paste it in SkinGrid", "Paste the key in the Steam key field, then save. SkinGrid checks that it works."],
      ],
    },
    grid: {
      title: "Get your SteamGridDB key",
      steps: [
        [
          "Sign in to SteamGridDB",
          "Go to [steamgriddb.com](https://www.steamgriddb.com/) and sign in with your Steam account. It's free.",
        ],
        [
          "Create a key",
          "Open [Preferences, then API](https://www.steamgriddb.com/profile/preferences/api), and create a key if the page doesn't show one yet.",
        ],
        ["Copy the key", "Copy all of it, and don't share it with anyone."],
        ["Paste it in SkinGrid", "Paste the key in the SteamGridDB key field, then save. SkinGrid checks that it works."],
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

  putBack: {
    message: (count: number, games: string[]) =>
      `${count === 1 ? "1 image was" : `${count} images were`} missing from Steam and ${count === 1 ? "has" : "have"} been put back${games.length ? `: ${games.join(", ")}` : ""}.`,
    remove: "Remove from Steam",
    keep: "Keep",
    failed: (reason: string) => `The app couldn't keep a copy of your images. ${reason}`,
  },

  update: {
    title: "Version",
    available: (version: string) => `Version ${version} is available.`,
    download: "See the new version",
    later: "Later",
    check: "Check for updates",
    checking: "Checking…",
    upToDate: (time: string) => `up to date (checked at ${time})`,
    latest: "SkinGrid is up to date",
    failed: "The search failed.",
    help: "Download the new SkinGrid.exe and use it instead of the old one. Your settings and keys are kept.",
  },

  tour: {
    welcome: "Welcome!",
    offer: "Would you like a quick tour? It takes about a minute, and you can start it again from the settings.",
    start: "Take the tour",
    skip: "No thanks",
    stop: "Skip",
    back: "Back",
    next: "Next",
    finish: "Done",
    step: (number: number, total: number) => `${number} of ${total}`,
    steps: {
      library: ["Your games", "Click a game to see its images. The menu and the switch filter the list, and you can drag the bar on its right to make it wider."],
      source: ["Your family's games", "Switch to Family to see the games your Steam family shares with you."],
      slots: [
        "Three types of images",
        "The cover is the vertical image in the library, the wide cover is its horizontal version, and the banner is the big image at the top of the game's page.",
      ],
      import: ["Import an image", "Already have an image on this computer? Import it as a PNG, JPEG or WebP. The app suggests its type, and you can crop it."],
      filters: ["Display and filters", "Filters shows NSFW images only, or hides animated images. Next to it, change the size of the images."],
      results: ["Choose an image", "Click an image to choose it. The magnifying glass shows it full size."],
      actions: ["Use your images", "Apply them in Steam or download them. Remove brings the original images back. If Steam needs a restart to show them, a button appears here."],
      settings: ["Settings", "Find all your images in Steam, change the language, or let the app put back an image that Steam lost."],
    } satisfies Record<string, [title: string, text: string]>,
  },

  errors: {
    missing_key: "Add your Steam key to continue.",
    invalid_key: "Steam rejected this key. Check that you copied all of it.",
    missing_grid_key: "Add your SteamGridDB key in the settings to see images.",
    invalid_grid_key: "SteamGridDB rejected this key. Check it in the settings.",
    invalid_steam_id: "This account isn't recognized. Paste the profile address or its SteamID64.",
    profile_not_found: "No Steam profile has this name.",
    private_library:
      "This account's game list is private. Use a key from the same account, or make your game details public in Steam.",
    login_required: "Sign in to Steam to see your family's games.",
    login_cancelled: "Steam sign-in was cancelled.",
    family_refused: "You are signed in, but Steam won't give your family's list to the app.",
    wrong_account: "You signed in with a different account from the one in the settings.",
    no_family: "This account isn't in a Steam family.",
    steam_not_found: "Steam wasn't found on this computer.",
    account_not_on_computer: "This Steam account has never been used on this computer. Sign in with it in Steam first.",
    game_running: "A game is running. Quit it before restarting Steam.",
    steam_still_open: "Steam didn't close. Close it yourself, then try again.",
    unknown_image: "This image can't be used. Choose a PNG, JPEG or WebP file.",
    rate_limited: "Too many requests. Try again in a few minutes.",
    timeout: "The server is taking too long to answer. Try again in a moment.",
    bad_response: "The server sent an unexpected answer. Try again in a moment.",
  } as Record<string, string>,
  serverError: (code: string) => `The server answered with error ${code}. Try again in a moment.`,
  networkError: (cause: string) => `Couldn't reach the server (${cause}).`,
  storageError: (cause: string) => `Couldn't save the files (${cause}).`,
  unknownError: (cause: string) => `Error: ${cause}`,
};
