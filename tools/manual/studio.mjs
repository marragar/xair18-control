// Lo comun a todos los temas del manual: arrancar la app sobre la mesa simulada,
// hacer capturas con numeros y grabar videos con rotulos y voz.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const HERE = dirname(fileURLToPath(import.meta.url));
export const ROOT = join(HERE, "../..");
// La web (web/images.mjs) saca las mismas capturas a otro sitio y sin numeros.
export const IMAGES = process.env.MANUAL_IMAGES ?? join(ROOT, "docs/manual/img");
const MARKS = process.env.MANUAL_MARKS !== "none";
export const VIDEOS = join(ROOT, "docs/manual/videos");

const WIDTH = 1280;
const HEIGHT = 720;
/** Alto de la franja de rotulos de los videos. */
const BAND = 80;
/** El movil de un musico, en vertical y con rotulos mas altos. */
const PHONE = { width: 390, height: 720 };
const PHONE_BAND = 130;

// Voz sintetizada en este equipo con Piper (ver README). "none" la quita.
const VOICE = process.env.MANUAL_VOICE ?? "es_ES-davefx-medium";
const SPEAKER = process.env.MANUAL_SPEAKER ?? "0";
/** Duracion de cada sonido: menos de 1 es hablar mas deprisa. */
const PACE = "0.9";
const PYTHON = join(HERE, ".venv/bin/python");
const VOICES = join(HERE, ".voices");
const HAS_VOICE =
  VOICE !== "none" && existsSync(PYTHON) && existsSync(join(VOICES, `${VOICE}.onnx`));
/** Como hay que escribir algunas cosas para que las diga bien. */
const SPOKEN = [
  [/\bMute\b/g, "Miut"],
  [/\bIP\b/g, "I P"],
  [/\bQR\b/g, "cu erre"],
  [/\bLR\b/g, "ele erre"],
  [/\bB1\b/g, "be uno"],
  [/\bdB\b/g, "decibelios"],
  [/\b48 V\b/g, "cuarenta y ocho voltios"],
  [/\b[Ll]ow-cut\b/g, "lou cat"],
  [/\b[Gg]ate\b/g, "gueit"],
  [/\b[Ff]ader\b/g, "féider"],
  [/[«»]/g, ""],
];

/** Sintetiza `text` en `file` y devuelve cuanto dura. */
function synthesize(text, file) {
  const spoken = SPOKEN.reduce((out, [from, to]) => out.replace(from, to), text);
  execFileSync(
    PYTHON,
    ["-m", "piper", "-m", VOICE, "--data-dir", VOICES, "-s", SPEAKER]
      .concat(["--length-scale", PACE, "-f", file, "--", spoken]),
    { stdio: ["ignore", "ignore", "pipe"] },
  );
  const probe = ["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file];
  return Number(execFileSync("ffprobe", probe).toString());
}

// Como encontrar lo que sale en todos los temas.
export const button = (page, name) => page.getByRole("button", { name, exact: true });
export const section = (page, name) =>
  page.getByRole("navigation", { name: "Secciones" }).getByRole("button", { name, exact: true });
export const knob = (page, label) => page.locator(`input[aria-label="${label}"] + .cap`);

export async function openStudio() {
  const server = await createServer({
    root: ROOT,
    configFile: join(ROOT, "vite.config.ts"),
    // Sin vigilar archivos: no se edita nada mientras tanto.
    server: { port: 5199, strictPort: false, watch: null },
    logLevel: "warn",
  });
  await server.listen();
  const url = server.resolvedUrls.local[0];
  if (!HAS_VOICE && VOICE !== "none") console.warn("Sin Piper: los videos salen sin voz.");
  const browser = await chromium.launch({ channel: process.env.MANUAL_BROWSER ?? "chrome" });
  const problems = [];

  /** Una pagina sobre la mesa simulada, apuntando lo que falle. */
  async function open(context) {
    await context.addInitScript({ path: join(HERE, "desk.js") });
    const page = await context.newPage();
    page.on("pageerror", (e) => problems.push(e.message));
    page.on("console", (m) => {
      if (m.type() !== "error" && m.type() !== "warning") return;
      // Vite en desarrollo no sirve icono de pestana.
      if (!m.location().url.endsWith("/favicon.ico")) problems.push(m.text());
    });
    return page;
  }

  return {
    problems,
    /** La app recien abierta. `found`: si la busqueda encuentra la mesa. `sub`: ver desk.js. */
    async app({ found = true, sub, live } = {}) {
      const context = await browser.newContext({
        viewport: { width: WIDTH, height: HEIGHT },
        deviceScaleFactor: 1.5,
        locale: "es-ES",
      });
      await context.addInitScript((options) => (window.__deskOptions = options), { found, sub, live });
      const page = await open(context);
      await page.goto(url);
      await page.evaluate(() => document.fonts.ready);
      return page;
    },
    /** La app ya conectada a la mesa, en la pantalla de mezcla. */
    async connected(options) {
      const page = await this.app(options);
      await button(page, "Conectar").first().click();
      await page.getByRole("slider", { name: "Fader canal 1", exact: true }).waitFor();
      return page;
    },
    /** El movil de un musico ya dentro de su escucha. `phone`: ver desk.js. */
    async phone(phone = {}) {
      const context = await browser.newContext({
        viewport: PHONE,
        deviceScaleFactor: 2,
        isMobile: true,
        hasTouch: true,
        locale: "es-ES",
      });
      await context.addInitScript((options) => (window.__deskOptions = options), { phone });
      const page = await open(context);
      await page.goto(`${url}#k=ejemplo1`);
      await page.getByRole("heading", { name: "Tu escucha" }).waitFor();
      await page.evaluate(() => document.fonts.ready);
      return page;
    },
    async close() {
      await browser.close();
      await server.close();
    },
  };
}

/** Captura, con circulos numerados junto a los elementos de `marks`; `height` la recorta. */
export async function shot(page, name, { marks = [], height } = {}) {
  const size = page.viewportSize();
  height ??= size.height;
  if (height > size.height) await page.setViewportSize({ width: size.width, height });
  // El raton, donde no resalte ningun boton.
  await page.mouse.move(0, 0);
  const points = [];
  for (const [i, { at, x = 0, y = 0 }] of (MARKS ? marks : []).entries()) {
    const box = await at.boundingBox();
    points.push({ n: i + 1, left: box.x + box.width * x, top: box.y + box.height * y });
  }
  await page.evaluate((list) => {
    for (const { n, left, top } of list) {
      const dot = document.createElement("div");
      dot.className = "manual-mark";
      dot.textContent = n;
      dot.style.cssText = `position:fixed;left:${left - 15}px;top:${top - 15}px;width:30px;
        height:30px;border-radius:50%;background:#ff3d7f;color:#fff;border:2px solid #fff;
        font:700 16px/26px sans-serif;text-align:center;z-index:99999;
        box-shadow:0 2px 8px #000a;pointer-events:none`;
      (document.querySelector("dialog[open]") ?? document.body).append(dot);
    }
  }, points);
  mkdirSync(IMAGES, { recursive: true });
  const clip = { x: 0, y: 0, width: size.width, height };
  await page.screenshot({ path: join(IMAGES, `${name}.png`), clip });
  await page.evaluate(() => document.querySelectorAll(".manual-mark").forEach((e) => e.remove()));
  if (height > size.height) await page.setViewportSize(size);
}

/** Un video hecho fotograma a fotograma: se regraba igual cuando haga falta. */
export function recorder({ phone = false } = {}) {
  const { width, height } = phone ? PHONE : { width: WIDTH, height: HEIGHT };
  const band = phone ? PHONE_BAND : BAND;
  const dir = mkdtempSync(join(tmpdir(), "xair-manual-"));
  const frames = [];
  let page;
  let cursor = { x: width / 2, y: height / 2 };
  let caption = "";
  /** Segundos de video grabados, frases dichas y cuando acaba la ultima. */
  let clock = 0;
  let spokenUntil = 0;
  const clips = [];

  async function capture(duration) {
    const file = join(dir, `${String(frames.length).padStart(5, "0")}.jpg`);
    await page.screenshot({ path: file, type: "jpeg", quality: 92 });
    frames.push({ file, duration });
    clock += duration;
  }

  /** Cursor y rotulo, que van dibujados dentro de la pagina. */
  async function overlay() {
    await page.evaluate(
      ({ cursor, caption, band, phone }) => {
        const make = (id, css, html = "") => {
          let node = document.getElementById(id);
          if (!node) {
            node = document.createElement("div");
            node.id = id;
            node.style.cssText = css;
            node.innerHTML = html;
          }
          // Un dialogo abierto tapa lo demas: entonces van dentro de el.
          const top = document.querySelector("dialog[open]") ?? document.body;
          if (node.parentElement !== top) top.append(node);
          return node;
        };
        make(
          "manual-layout",
          "",
          `<style>*{user-select:none!important}.app{height:calc(100vh - ${band}px)!important}
            dialog[open]{max-height:calc(100vh - ${band + 24}px)!important;margin-top:12px}</style>`,
        );
        make(
          "manual-caption",
          `position:fixed;left:0;right:0;bottom:0;height:${band}px;background:#000;color:#fff;
           font:500 ${phone ? 20 : 24}px/1.3 'Barlow Semi Condensed',sans-serif;display:flex;
           align-items:center;justify-content:center;text-align:center;
           padding:0 ${phone ? 18 : 40}px;box-sizing:border-box;
           z-index:99990`,
        ).textContent = caption;
        const pointer = make(
          "manual-cursor",
          "position:fixed;z-index:99999;pointer-events:none;width:24px;height:24px",
          phone
            ? `<div style="width:36px;height:36px;margin:-16px 0 0 -15px;border-radius:50%;
              background:#fff6;border:2px solid #fff;box-shadow:0 0 6px #000a"></div>`
            : `<svg viewBox="0 0 24 24" width="24" height="24"><path d="M3 2l7.5 19 2.6-7.9L21 10.5z"
            fill="#fff" stroke="#000" stroke-width="1.5" stroke-linejoin="round"/></svg>`,
        );
        pointer.style.left = `${cursor.x - 3}px`;
        pointer.style.top = `${cursor.y - 2}px`;
      },
      { cursor, caption, band, phone },
    );
  }

  /** Espera a que acabe de hablar, dejando un respiro. */
  async function pause() {
    while (clock < spokenUntil + 0.3) await capture(0.1);
  }

  /** Empieza a decir `text` aqui. Devuelve cuanto dura. */
  function narrate(text) {
    if (!HAS_VOICE) return 0;
    const file = join(dir, `voz-${clips.length}.wav`);
    const seconds = synthesize(text, file);
    clips.push({ file, at: clock });
    spokenUntil = clock + seconds;
    return seconds;
  }

  const video = {
    async use(next) {
      page = next;
      await page.setViewportSize({ width, height: height + band });
      await overlay();
    },
    /** Pantalla de titulo. */
    async title(text, detail, seconds = 2.5) {
      await page.evaluate(
        ({ text, detail, phone }) => {
          const node = document.createElement("div");
          node.id = "manual-title";
          node.style.cssText = `position:fixed;inset:0;background:#0d1014;color:#fff;
            display:flex;flex-direction:column;align-items:center;justify-content:center;
            gap:16px;font-family:'Barlow Semi Condensed',sans-serif;z-index:100000;
            text-align:center;padding:0 24px;box-sizing:border-box`;
          const h = document.createElement("div");
          h.textContent = text;
          h.style.cssText = `font-size:${phone ? 40 : 56}px;font-weight:700`;
          const p = document.createElement("div");
          p.textContent = detail;
          p.style.cssText = `font-size:${phone ? 21 : 26}px;opacity:.75`;
          node.append(h, p);
          document.body.append(node);
        },
        { text, detail, phone },
      );
      await pause();
      await capture(Math.max(seconds, narrate(`${text}. ${detail}.`) + 0.5));
      await page.evaluate(() => document.getElementById("manual-title").remove());
    },
    /** Pone un rotulo y lo deja el tiempo de leerlo. */
    async say(text, seconds) {
      await pause();
      caption = text;
      await overlay();
      const spoken = narrate(text);
      // Sin duracion, el rotulo se queda hasta que se ha podido leer y oir.
      await video.wait(seconds ?? Math.max(2.5, text.length / 16, spoken));
    },
    async wait(seconds) {
      for (let i = 0; i < Math.round(seconds * 10); i += 1) await capture(0.1);
    },
    /** Lleva el cursor al centro de `locator`. */
    async point(locator) {
      await locator.scrollIntoViewIfNeeded();
      const box = await locator.boundingBox();
      const to = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
      const from = cursor;
      const steps = 18;
      for (let i = 1; i <= steps; i += 1) {
        const t = i / steps;
        const ease = t * t * (3 - 2 * t);
        cursor = { x: from.x + (to.x - from.x) * ease, y: from.y + (to.y - from.y) * ease };
        await page.mouse.move(cursor.x, cursor.y);
        await overlay();
        await capture(1 / 30);
      }
    },
    async click(locator) {
      await video.point(locator);
      await page.mouse.down();
      await page.mouse.up();
      await overlay();
      await video.wait(0.5);
    },
    async doubleClick(locator) {
      await video.point(locator);
      await page.mouse.dblclick(cursor.x, cursor.y);
      await overlay();
      await video.wait(0.8);
    },
    /** Arrastra `locator`: `by` pixeles en vertical (negativo = arriba) y `across` en horizontal. */
    async drag(locator, by, across = 0) {
      await video.point(locator);
      await page.mouse.down();
      const start = { ...cursor };
      const steps = 30;
      for (let i = 1; i <= steps; i += 1) {
        cursor = { x: start.x + (across * i) / steps, y: start.y + (by * i) / steps };
        await page.mouse.move(cursor.x, cursor.y);
        await overlay();
        await capture(1 / 30);
      }
      await page.mouse.up();
      await video.wait(0.4);
    },
    async save(name) {
      await pause();
      mkdirSync(VIDEOS, { recursive: true });
      const list = join(dir, "frames.txt");
      const lines = frames.map((f) => `file '${f.file}'\nduration ${f.duration.toFixed(4)}`);
      // El demuxer concat ignora la duracion del ultimo si no se repite.
      lines.push(`file '${frames.at(-1).file}'`);
      writeFileSync(list, lines.join("\n"));
      const out = join(VIDEOS, `${name}.mp4`);
      // Cada frase entra en su momento; juntas se igualan a un volumen normal.
      const delayed = clips.map((c, i) => `[${i + 1}:a]adelay=${Math.round(c.at * 1000)}:all=1[a${i}]`);
      const mix = `${clips.map((_, i) => `[a${i}]`).join("")}amix=inputs=${clips.length}:normalize=0`;
      const audio = clips.length
        ? ["-filter_complex", `${delayed.join(";")};${mix},loudnorm=I=-16:TP=-1.5,aresample=48000[a]`]
            .concat(["-map", "0:v", "-map", "[a]", "-c:a", "aac", "-b:a", "128k"])
        : [];
      execFileSync(
        "ffmpeg",
        ["-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", list]
          .concat(clips.flatMap((c) => ["-i", c.file]), audio)
          .concat(["-vf", "fps=30,format=yuv420p", "-c:v", "libx264", "-crf", "22"])
          .concat(["-movflags", "+faststart", out]),
      );
      rmSync(dir, { recursive: true, force: true });
      return out;
    },
  };
  return video;
}
