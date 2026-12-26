// Tema 7, segunda parte: las herramientas de durante el concierto.
import { button, recorder, section, shot } from "../studio.mjs";

const tool = (page, name) =>
  page.getByRole("navigation", { name: "Herramientas" }).getByRole("button", { name, exact: true });
const bell = (page) => page.getByRole("button", { name: /^Avisos:/ });
const automix = (page) => page.getByRole("button", { name: /^Automezcla:/ });
const mic = (page, name) => page.locator("ul.mics").getByRole("button", { name, exact: true });
const inMacro = (page, name) =>
  page.getByRole("group", { name: "En qué canales" }).getByRole("button", { name });
const macro = (page) => page.getByRole("button", { name: /^Descanso/ });
const link = (page, odd) => button(page, `Enlazar los buses ${odd}-${odd + 1}`);
const assist = (page) => page.getByRole("button", { name: /^GainAssist: / });
const louder = (page) => button(page, "+6 dB");
/** Un canal que roza el maximo, otro sin senal y otro en mute que suena. */
const DESK = { live: true };

async function open(page, name) {
  await section(page, "Herramientas").click();
  await tool(page, name).click();
}

/** La macro del descanso: fuera voces y guitarra, y sube la musica. `press` pulsa o mueve el cursor. */
async function build(page, press) {
  await press(button(page, "Nueva macro"));
  await page.getByRole("textbox", { name: "Nombre" }).fill("Descanso");
  await page.getByRole("textbox", { name: "Nombre" }).blur();
  for (const name of [/^01\s*Voz$/, /^02\s*Coro$/, /^03\s*Guitarra$/]) {
    await press(inMacro(page, name));
  }
  await press(button(page, "Añadir a la macro"));
  await page.getByRole("combobox", { name: "Qué hace" }).selectOption("fader");
  await press(inMacro(page, /Música$/));
  await press(button(page, "Añadir a la macro"));
}

async function screenshots(studio) {
  const page = await studio.connected(DESK);
  const click = (locator) => locator.click();

  await button(page, "Modo concierto").click();
  await section(page, "Canal").click();
  await page.waitForTimeout(800);
  await shot(page, "07-concierto");
  await button(page, "En concierto").click();
  await button(page, "Desbloquear").click();

  await open(page, "Vigilante");
  await page.waitForTimeout(12_000);
  await shot(page, "07-vigilante");
  await bell(page).click();
  await shot(page, "07-avisos");
  await button(page, "Listo").click();

  await tool(page, "Macros").click();
  await build(page, click);
  await page.locator("dialog[open]").evaluate((node) => (node.scrollTop = 0));
  await shot(page, "07-macro", { height: 1100 });
  await button(page, "Listo").click();

  await tool(page, "Automezcla de voces").click();
  await page.waitForTimeout(800);
  await automix(page).click();
  await mic(page, "Voz").click();
  await mic(page, "Coro").click();
  await page.waitForTimeout(500);
  await shot(page, "07-automix", { height: 850 });

  await tool(page, "Panorama surround").click();
  await link(page, 1).click();
  await link(page, 3).click();
  await page.waitForTimeout(800);
  await shot(page, "07-surround");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected(DESK);
  const click = (locator) => video.click(locator);
  await video.use(page);
  await video.title("Durante el concierto", "Las herramientas para no perderte nada en directo");

  await video.say("Antes de empezar, pon el modo concierto: evita cambiar cosas sin querer.", 1);
  await video.click(button(page, "Modo concierto"));
  await video.click(section(page, "Canal"));
  await video.wait(2.5);
  await video.click(button(page, "En concierto"));
  await video.click(button(page, "Desbloquear"));

  await video.say("El vigilante te avisa de lo que va mal y lo arregla de un toque.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "Vigilante"));
  await video.wait(2);
  await video.say("Lo mismo sale en la campana de arriba, estés en la pantalla que estés.", 1);
  await video.click(bell(page));
  await video.wait(3);
  await video.click(button(page, "Listo"));

  await video.say("Una macro hace varios cambios a la vez. Por ejemplo, para el descanso.", 1);
  await video.click(tool(page, "Macros"));
  await build(page, click);
  await video.wait(1.5);
  await video.click(button(page, "Listo"));
  await video.click(macro(page));
  await video.click(section(page, "Mezcla"));
  await video.wait(2.5);

  await video.say("Con GainAssist, subes la ganancia y todo se sigue oyendo igual.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "GainAssist"));
  await video.click(assist(page));
  await video.click(section(page, "Canal"));
  await video.wait(1);
  await video.click(louder(page));
  await video.wait(1.5);
  await video.say("El fader ha bajado lo mismo que ha subido la ganancia.", 1);
  await video.click(section(page, "Mezcla"));
  await video.wait(2);

  await video.say("Para charlas, la automezcla abre solo el micro de quien habla.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "Automezcla de voces"));
  await video.click(automix(page));
  await video.click(mic(page, "Voz"));
  await video.click(mic(page, "Coro"));
  await video.wait(1.5);

  await video.say("Y con altavoces también detrás, el panorama surround reparte un canal.", 1);
  await video.click(tool(page, "Panorama surround"));
  await video.click(link(page, 1));
  await video.click(link(page, 3));
  await video.wait(3);
  const out = await video.save("07-en-directo");
  await page.context().close();
  return out;
}

export default { screenshots, film };
