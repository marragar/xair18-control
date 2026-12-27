// Las capturas de la web: las del manual, sin numeros y recortadas a lo que importa.
// Uso: node web/images.mjs (necesita lo mismo que tools/manual: ver su README).
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const OUT = at("public/img/");

// Recortes [ancho, alto, x, y] sobre capturas de 1920 de ancho.
const TOOL = [1195, 900, 537, 100]; // sin el menu ni la lista de herramientas
const SCREEN = [1587, 1000, 145, 80]; // sin el menu ni el principal
const LOG = [1195, 900, 537, 740]; // «Quien ha tocado que», debajo de las copias
const DIALOG = [1000, 753, 460, 270]; // la ventana de una macro

// imagen de la web: [captura del manual, ancho final, recorte]
const SHOTS = {
  mezcla: ["01-mezcla", 1920],
  "no-responde": ["09-no-responde", 1000],
  movil: ["08-movil", 620],
  servir: ["08-servir", 1100, SCREEN],
  concierto: ["07-concierto", 1100, SCREEN],
  copias: ["06-copias", 1100, TOOL],
  registro: ["06-copias", 1100, LOG],
  cambios: ["06-cambios", 1100, TOOL],
  lista: ["06-lista", 1100, TOOL],
  hoja: ["07-hoja", 1100, TOOL],
  ganancias: ["07-ganancias", 1100, TOOL],
  acoples: ["07-acoples", 1100, TOOL],
  choques: ["07-choques", 1100, TOOL],
  autoeq: ["07-autoeq", 1100, TOOL],
  prueba: ["07-prueba", 1100, TOOL],
  vigilante: ["07-vigilante", 1100, TOOL],
  macro: ["07-macro", 1100, DIALOG],
  automix: ["07-automix", 1100, TOOL],
};

const convert = (from, to, filter, ...options) =>
  execFileSync("ffmpeg", ["-y", "-loglevel", "error", "-i", from, "-vf", filter, ...options, to]);

const dir = mkdtempSync(join(tmpdir(), "xair-web-"));
try {
  const topics = ["01", "06", "07", "08", "09"];
  execFileSync("node", ["build.mjs", "--images", ...topics], {
    cwd: at("../tools/manual"),
    env: { ...process.env, MANUAL_IMAGES: dir, MANUAL_MARKS: "none" },
    stdio: "inherit",
  });
  for (const [name, [shot, width, crop]] of Object.entries(SHOTS)) {
    const cut = crop ? `crop=${crop.join(":")},` : "";
    const filter = `${cut}scale=${width}:-2:flags=lanczos`;
    convert(join(dir, `${shot}.png`), join(OUT, `${name}.webp`), filter, "-quality", "84");
  }
  // La imagen que sale al compartir el enlace.
  convert(join(dir, "01-mezcla.png"), at("public/og.jpg"), "crop=1920:1008:0:0,scale=1200:630", "-q:v", "3");
} finally {
  rmSync(dir, { recursive: true, force: true });
}
