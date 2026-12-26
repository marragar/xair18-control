// Tema 5: los cuatro efectos, el delay al tempo, el insert de un canal y lo que
// sale por cada conector.
import { button, knob, recorder, section, shot } from "../studio.mjs";

const rack = (page, n) =>
  page.getByRole("group", { name: "Procesadores" }).getByRole("button", { name: `FX ${n}` });
const catalog = (page, name) => page.getByRole("button", { name: new RegExp(`^${name} \\d`) });
const tab = (page, name) => page.getByRole("button", { name, exact: true }).first();
const routingTab = (page, name) =>
  page.getByRole("group", { name: "Routing" }).getByRole("button", { name });
const output = (page, name) => page.getByRole("combobox", { name: `Qué sale por ${name}` });
const inserted = (page) => page.getByRole("combobox", { name: "Efecto insertado" });
const tapButton = (page) => button(page, "Marca aquí");
const applyDelay = (page) => page.getByRole("button", { name: /^Poner el delay/ });
const who = (page, name) =>
  page.getByRole("group", { name: "Escucha" }).getByRole("button", { name });
/** El bus 6 alimenta un subgrave. */
const DESK = { sub: 6 };

/** Cuatro golpes a medio segundo: 120 pulsos por minuto. */
async function tapTempo(page, after = async () => {}) {
  for (let i = 0; i < 4; i += 1) {
    const start = Date.now();
    await tapButton(page).click();
    await after();
    await page.waitForTimeout(Math.max(0, 500 - (Date.now() - start)));
  }
}

async function screenshots(studio) {
  const page = await studio.connected(DESK);
  await section(page, "Efectos").click();
  await page.waitForTimeout(1200);
  await shot(page, "05-efectos", {
    marks: [
      { at: rack(page, 1), x: 0.92, y: 0.2 },
      { at: button(page, "Cambiar efecto"), x: 0.95, y: 0.1 },
      { at: page.getByRole("heading", { name: "Quién manda a este efecto" }), x: 1, y: 0.4 },
      { at: button(page, "Mute de la vuelta del efecto 1"), x: 0.97, y: 0.12 },
    ],
  });
  await button(page, "Cambiar efecto").click();
  await shot(page, "05-catalogo");
  await button(page, "Cerrar").click();

  await section(page, "Herramientas").click();
  await button(page, "Tempo para el delay").click();
  await tapTempo(page);
  await shot(page, "05-tempo");

  await section(page, "Canal").click();
  await tab(page, "Insert").click();
  await inserted(page).selectOption({ label: "FX 4 A · Dual de-esser" });
  await button(page, "Insert desactivado").click();
  await page.waitForTimeout(1200);
  await shot(page, "05-insert");

  await section(page, "Routing").click();
  await routingTab(page, "Salidas aux y LR").click();
  await page.waitForTimeout(1200);
  await shot(page, "05-salidas");

  await section(page, "Escuchas").click();
  await who(page, /Sub/).click();
  await page.waitForTimeout(1200);
  await shot(page, "05-subgrave");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected(DESK);
  await video.use(page);
  await video.title("Efectos y salidas", "Reverb, delay, inserts y lo que sale por cada conector");

  await video.say("La mesa tiene cuatro procesadores de efectos, en «Efectos».", 1);
  await video.click(section(page, "Efectos"));
  await video.say("Eliges uno y ves qué lleva cargado y sus ajustes.", 1);
  await video.click(rack(page, 2));
  await video.wait(1);
  await video.click(rack(page, 1));
  await video.say("A la derecha, quién le manda y cuánto vuelve a la mezcla.", 1);
  await video.drag(knob(page, "Envío de canal 1 al efecto 1"), 0, 80);
  await video.drag(knob(page, "Vuelta del efecto 1"), 0, -60);
  await video.wait(1);
  await video.say("«Cambiar efecto» abre el catálogo, con un dibujo por efecto.", 1);
  await video.click(button(page, "Cambiar efecto"));
  await video.wait(1);
  await video.say("Si no conoces uno, la interrogación cuenta qué es y para qué sirve.", 1);
  await video.click(button(page, "Qué es Ambience"));
  await video.wait(3);
  await video.say("Antes de cargar, pregunta.", 0.5);
  await video.click(button(page, "Cargar"));
  await video.wait(1);
  await video.click(button(page, "Sí, cargarlo"));
  await video.wait(1);

  await video.say("Para poner el delay al ritmo de la canción, marca el pulso en Herramientas.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(button(page, "Tempo para el delay"));
  await video.point(tapButton(page));
  await tapTempo(page, () => video.wait(0.1));
  await video.wait(1);
  await video.click(applyDelay(page));
  await video.wait(2);

  await video.say("Un efecto también se puede insertar en un canal, desde «Insert».", 1);
  await video.click(section(page, "Canal"));
  await video.click(tab(page, "Insert"));
  await video.point(inserted(page));
  await inserted(page).selectOption({ label: "FX 4 A · Dual de-esser" });
  await video.wait(1);
  await video.click(button(page, "Insert desactivado"));
  await video.wait(2);

  await video.say("En «Routing» se decide qué mezcla sale por cada conector.", 1);
  await video.click(section(page, "Routing"));
  await video.click(routingTab(page, "Salidas aux y LR"));
  await video.say("Con un subgrave: dale un bus propio y sácalo por la salida donde esté.", 1.5);
  await video.point(output(page, "Aux 6"));
  await video.wait(3);
  await video.say("Lo que manda cada canal a ese bus se ajusta en «Escuchas».", 1);
  await video.click(section(page, "Escuchas"));
  await video.click(who(page, /Sub/));
  await video.wait(3);
  const out = await video.save("05-efectos");
  await page.context().close();
  return out;
}

export default { screenshots, film };
