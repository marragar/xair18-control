// Tema 3: abrir un canal y ajustar previo, EQ, compresor, gate y presets.
import { button, knob, recorder, shot } from "../studio.mjs";

const tab = (page, name) =>
  page.getByRole("group", { name: "Bloques del canal" }).getByRole("button", { name, exact: true });
const ball = (page, n) => page.getByRole("button", { name: new RegExp(`^Banda ${n}:`) });
const strip = (page) => page.getByRole("combobox", { name: "Canal", exact: true });
const preset = (page, name) =>
  page.getByRole("group", { name: "Presets" }).getByRole("button", { name, exact: true });

/** Cambiar de pestana conserva el desplazamiento: se vuelve arriba. */
const scrollUp = (page) =>
  page.evaluate(() => document.querySelectorAll(".single, .blocks").forEach((e) => (e.scrollTop = 0)));

async function open(studio) {
  const page = await studio.connected();
  await button(page, "Abrir canal 1: Voz").click();
  await tab(page, "General").waitFor();
  return page;
}

async function screenshots(studio) {
  const page = await open(studio);
  await page.waitForTimeout(2000);
  await shot(page, "03-canal", {
    marks: [
      { at: strip(page), x: 1, y: 1 },
      { at: page.getByRole("textbox", { name: "Nombre" }), x: 1, y: 1 },
      { at: page.getByRole("button", { name: "Símbolo" }), x: 1, y: 1 },
      { at: page.getByRole("group", { name: "Bloques del canal" }), x: 0, y: 0.5 },
      { at: button(page, "Fijar como antes"), x: 1.05, y: 0.5 },
    ],
  });

  await tab(page, "Previo").click();
  await page.waitForTimeout(1200);
  await shot(page, "03-previo", { height: 960 });

  await tab(page, "EQ").click();
  await page.waitForTimeout(1200);
  await shot(page, "03-eq", { height: 880 });

  await tab(page, "Comp").click();
  await page.waitForTimeout(5500);
  await shot(page, "03-comp", { height: 900 });

  await strip(page).selectOption("ch7");
  await tab(page, "Gate").click();
  await button(page, "Gate: quitado").click();
  const threshold = page.getByRole("textbox", { name: "Umbral, valor" });
  await threshold.fill("-30");
  await threshold.blur();
  await page.waitForTimeout(5500);
  await shot(page, "03-gate", { height: 900 });

  await strip(page).selectOption("ch1");
  await tab(page, "General").click();
  await button(page, "Presets").click();
  await page.waitForTimeout(1200);
  await shot(page, "03-presets");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await video.use(page);
  await video.title("Ajustar un canal", "Previo, ecualizador, compresor y gate");

  await video.say("Toca el nombre de un canal para abrirlo.", 1);
  await video.click(button(page, "Abrir canal 1: Voz"));
  await video.wait(1);
  await video.say("Aquí está todo lo del canal. Las pestañas enseñan cada parte en grande.", 1);
  await video.point(tab(page, "Previo"));
  await video.wait(2);

  await video.say("En «Previo» está la ganancia: cuánto se amplifica lo que entra.", 1);
  await video.click(tab(page, "Previo"));
  await video.click(button(page, "+1 dB"));
  await video.click(button(page, "+1 dB"));
  await video.say("Los 48 V, para los micrófonos que los necesitan, piden confirmación.", 1);
  await video.click(page.getByRole("button", { name: /^48 V/ }));
  await video.wait(2.5);
  await video.click(button(page, "Cancelar"));
  const lowCut = knob(page, "Frecuencia del low-cut");
  await lowCut.scrollIntoViewIfNeeded();
  await video.use(page);
  await video.say("El low-cut quita los graves que no hacen falta.", 1.5);
  await video.drag(lowCut, 0, 60);
  await video.wait(1.5);
  await scrollUp(page);

  await video.say("En el ecualizador, arrastra las bolas.", 1);
  await video.click(tab(page, "EQ"));
  await video.wait(1);
  await video.say("A los lados cambias la frecuencia. Arriba y abajo, cuánto sube o baja.", 1.5);
  await video.drag(ball(page, 2), 60, -50);
  await video.drag(ball(page, 3), -55, 40);
  await video.wait(1.5);

  await video.say("El compresor contiene lo que pasa del umbral, para que no se dispare.", 1);
  await video.click(tab(page, "Comp"));
  await video.wait(1);
  await video.drag(knob(page, "Umbral"), 0, -70);
  await video.wait(2.5);

  await video.say("El gate cierra el canal cuando no suena, por ejemplo en el bombo.", 1);
  await video.point(strip(page));
  await strip(page).selectOption("ch7");
  await video.wait(0.8);
  await video.click(tab(page, "Gate"));
  await video.click(button(page, "Gate: quitado"));
  await video.say("Sube el umbral hasta que solo se abra con los golpes.", 1);
  await video.drag(knob(page, "Umbral"), 0, 120);
  await video.wait(3);

  await strip(page).selectOption("ch1");
  await video.click(tab(page, "General"));
  await video.say("¿No sabes por dónde empezar? En «Presets» hay ajustes de partida.", 1);
  await video.click(button(page, "Presets"));
  await video.wait(1);
  await video.say("El del instrumento del canal sale marcado.", 1);
  await video.click(preset(page, "Voz"));
  await video.wait(1.5);
  await video.click(button(page, "Presets"));
  await video.click(tab(page, "EQ"));
  await video.say("Con «Antes» y «Ahora» comparas cómo sonaba y cómo suena.", 1);
  await video.click(button(page, "Antes"));
  await video.wait(2);
  await video.click(button(page, "Ahora"));
  await video.wait(2.5);
  const out = await video.save("03-ajustar-canal");
  await page.context().close();
  return out;
}

export default { screenshots, film };
