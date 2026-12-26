// Tema 9: que mirar cuando algo no va.
import { button, recorder, section, shot } from "../studio.mjs";

const strip = (page) => page.getByRole("button", { name: "Abrir canal 3: Guitarra" });
const mute = (page) => page.getByRole("button", { name: "Mute canal 3", exact: true });
const tab = (page, name) =>
  page.getByRole("group", { name: "Bloques del canal" }).getByRole("button", { name, exact: true });
const source = (page, name) =>
  page.getByRole("group", { name: "Entrada" }).getByRole("button", { name, exact: true });
const tool = (page, name) =>
  page.getByRole("navigation", { name: "Herramientas" }).getByRole("button", { name, exact: true });
const lost = (page) => page.getByText("no responde");
const drop = (page, on) => page.evaluate((on) => window.__desk.drop(on), on);
const signal = (page, level) => page.evaluate((level) => window.__desk.signal("ch3", level), level);

/** La guitarra no suena: esta en mute y escuchando el USB, sin que llegue nada. */
async function broken(studio) {
  const page = await studio.app();
  await page.evaluate(async () => {
    const { invoke } = window.__TAURI_INTERNALS__;
    await invoke("toggle_mute", { id: "ch3" });
    await invoke("set_param", { id: "ch3", param: "usb.input", value: 1 });
  });
  await signal(page, null);
  await button(page, "Conectar").first().click();
  await strip(page).waitFor();
  // Se apunta como esta la mesa, para tener luego con que comparar.
  await section(page, "Herramientas").click();
  await tool(page, "Qué ha cambiado").click();
  await button(page, "Comparar desde ahora").click();
  await button(page, "Comparar").waitFor();
  await section(page, "Mezcla").click();
  return page;
}

async function screenshots(studio) {
  const page = await broken(studio);
  await strip(page).click();
  await tab(page, "Previo").click();
  await page.waitForTimeout(1200);
  await shot(page, "09-entrada", {
    height: 800,
    marks: [
      { at: mute(page), x: 0.95, y: 0.1 },
      { at: source(page, "USB"), x: 1.1, y: 0 },
      { at: page.getByLabel("Ganancia actual"), x: 1.1, y: 0.2 },
      { at: page.getByRole("button", { name: /^48 V/ }), x: 1, y: 0 },
    ],
  });

  await section(page, "Mezcla").click();
  await mute(page).click();
  await signal(page, -18);
  await page.waitForTimeout(1500);
  await drop(page, true);
  await lost(page).first().waitFor({ timeout: 15_000 });
  await page.waitForTimeout(800);
  await shot(page, "09-no-responde");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await broken(studio);
  await video.use(page);
  await video.title("Si algo falla", "Qué mirar antes de ponerse nervioso");

  await video.say("Un canal no se oye. Primero: su Mute, su mando y el principal.", 1);
  await video.point(mute(page));
  await video.click(mute(page));
  await video.say("Si el medidor sigue quieto, no le llega señal. Ábrelo.", 1);
  await video.click(strip(page));
  await video.click(tab(page, "Previo"));
  await video.say("Mira la «Entrada»: en USB no escucha su conector.", 1);
  await video.click(source(page, "Analógica"));
  await signal(page, -18);
  await video.say("Ya llega. Si no, revisa cable, ganancia y 48 V.", 1);
  await video.point(page.getByRole("button", { name: /^48 V/ }));
  await video.wait(1.5);
  await video.say("Y el gate: con el umbral muy alto, tapa la señal.", 1);
  await video.click(tab(page, "Gate"));
  await video.wait(1.5);

  await video.click(section(page, "Mezcla"));
  await video.say("Si la mesa deja de responder, la app lo dice arriba.", 0.5);
  await drop(page, true);
  await video.wait(4.5);
  await video.say("Revisa corriente, cable y wifi. Al volver, lo lee todo otra vez.", 1);
  await drop(page, false);
  await video.wait(3);

  await video.say("Si algo ha cambiado y no sabes qué, mira «Qué ha cambiado».", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "Qué ha cambiado"));
  await video.click(button(page, "Comparar"));
  await video.wait(2);
  await video.say("Y en «Copias y registro», quién ha tocado cada cosa.", 1);
  await video.click(tool(page, "Copias y registro"));
  await video.point(page.getByRole("heading", { name: "Quién ha tocado qué" }));
  await video.wait(2);
  await video.say("Recuerda: el sonido lo hace la mesa. Sin la app, sigue sonando.", 3);
  const out = await video.save("09-si-algo-falla");
  await page.context().close();
  return out;
}

export default { screenshots, film };
