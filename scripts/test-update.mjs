// Met à jour la vraie app, avec un faux serveur à la place de GitHub.
//
//   node scripts/test-update.mjs prepare        ajoute à dist/ de quoi jouer la personne
//   node scripts/test-update.mjs <app> <app>    lance le test avec l'ancienne et la nouvelle version
//
// Les deux versions sont compilées en mode debug : lui seul accepte une autre adresse que GitHub.
// La nouvelle porte le numéro 9.9.9. Voir .github/workflows/update-test.yml.
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";

const INSTALL = "9.9.9";
const LATER = "9.9.8";
/** Aucune nouvelle version. */
const NOTHING = "0.0.1";

/** Dans la page de l'app. Le numéro annoncé par le faux serveur dit quoi faire. */
async function play(INSTALL) {
  const { invoke, transformCallback } = window.__TAURI_INTERNALS__;
  const update = await invoke("check_update");
  if (!update) return;
  const ready = await invoke("download_update", { progress: `__CHANNEL__:${transformCallback(() => {})}` });
  if (ready) await invoke(update.version === INSTALL ? "install_update" : "quit");
}

const [oldApp, newApp] = process.argv.slice(2);
if (oldApp === "prepare") {
  writeFileSync("dist/assets/update-test.js", `setTimeout(() => (${play})("${INSTALL}"), 1500);`);
  const page = readFileSync("dist/index.html", "utf8");
  writeFileSync("dist/index.html", page.replace("</body>", '<script src="/assets/update-test.js"></script></body>'));
  process.exit();
}

const windows = process.platform === "win32";
const NAME = "SkinGrid.exe";
/** Programme qui se ferme aussitôt : une nouvelle version qui ne s'ouvre pas. */
const BROKEN = windows ? join(process.env.SystemRoot, "System32", "whoami.exe") : "/bin/true";

/** La version publiée n'a pas de console, celles du test si. Or c'est par sa sortie que la
    nouvelle version répond à l'ancienne : elles doivent se ressembler sur ce point. */
function withoutConsole(app) {
  const program = readFileSync(app);
  // Champ « Subsystem » de l'en-tête : 2 pour une fenêtre, 3 pour une console.
  const field = program.readUInt32LE(0x3c) + 24 + 68;
  if (program.readUInt16LE(field) !== 3) throw new Error(`${app} is not a console program`);
  program.writeUInt16LE(2, field);
  writeFileSync(app, program);
}
if (windows) [oldApp, newApp].forEach(withoutConsole);

let served;
let announced;
/** L'app cherche une nouvelle version dès que son interface est affichée. */
let searches = 0;
const server = createServer((request, response) => {
  if (request.url === "/file") {
    announced = NOTHING;
    return response.end(served);
  }
  searches++;
  const asset = {
    name: NAME,
    state: "uploaded",
    size: served.length,
    browser_download_url: `${address}/file`,
    digest: `sha256:${createHash("sha256").update(served).digest("hex")}`,
  };
  response.end(JSON.stringify({ tag_name: `v${announced}`, assets: [asset] }));
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const address = `http://127.0.0.1:${server.address().port}`;

const start = (app) =>
  spawn(app, {
    stdio: ["ignore", "ignore", "inherit"],
    env: { ...process.env, STEAM_GRID_UPDATE_URL: `${address}/latest` },
  })
    .on("error", (error) => console.log(`Could not start: ${error.message}`))
    .on("exit", (code) => console.log(`  (first process closed with code ${code})`));

async function until(what, check) {
  for (let i = 0; i < 240; i++) {
    if (check()) return console.log(`  ${what}`);
    await pause(250);
  }
  throw new Error(`Never happened: ${what}`);
}

function stop(folder) {
  const [command, ...args] = windows ? ["taskkill", "/F", "/T", "/IM", NAME] : ["pkill", "-f", `${folder}/${NAME}`];
  try {
    execFileSync(command, args, { stdio: "ignore" });
  } catch {
    // Déjà fermée.
  }
}

async function scenario(name, version, update, run) {
  console.log(name);
  const folder = mkdtempSync(join(tmpdir(), "SkinGrid é "));
  const app = join(folder, NAME);
  copyFileSync(oldApp, app);
  served = readFileSync(update);
  announced = version;
  searches = 0;
  /** L'app attendue est en place, et rien d'autre ne traîne dans le dossier. */
  const only = (expected) => () => {
    try {
      return readdirSync(folder).join() === NAME && readFileSync(app).equals(readFileSync(expected));
    } catch {
      // Lu pendant que le fichier change de nom.
      return false;
    }
  };
  try {
    start(app);
    await until("the app opens", () => searches > 0);
    await until("it downloads the new version", () => announced === NOTHING);
    await run(app, only);
  } catch (error) {
    console.log(`Folder: ${readdirSync(folder)}. Searches: ${searches}.`);
    if (windows) console.log(execFileSync("tasklist").toString().match(/^(SkinGrid|msedgewebview2|whoami).*$/gim)?.join("\n"));
    throw error;
  } finally {
    stop(folder);
    await pause(1500);
    rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  }
}

// La nouvelle version efface l'ancienne une fois son interface affichée : sa disparition
// prouve qu'elle s'est ouverte.
await scenario("Normal update", INSTALL, newApp, async (app, only) => {
  await until("the new version is open, alone in the folder", only(newApp));
});

await scenario("New version that does not open", INSTALL, BROKEN, async (app, only) => {
  await until("the old version is back, alone in the folder", only(oldApp));
  const before = searches;
  await until("it is open again", () => searches > before);
});

await scenario("Installed at the next launch", LATER, newApp, async (app, only) => {
  await until("the new version waits", () => readdirSync(dirname(app)).includes(`${NAME}.ready`));
  await pause(3000);
  start(app);
  await until("the new version is open, alone in the folder", only(newApp));
});
server.close();
console.log("All good.");
process.exit();
