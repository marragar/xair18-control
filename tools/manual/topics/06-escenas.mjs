// Tema 6: escenas de la mesa, lista del concierto, que ha cambiado, copias y registro.
import { button, recorder, section, shot } from "../studio.mjs";

const tool = (page, name) =>
  page.getByRole("navigation", { name: "Herramientas" }).getByRole("button", { name, exact: true });
const slot = (page, name) => page.getByRole("button", { name: new RegExp(`^\\d\\d\\s*${name}`) });
const scopeCard = (page) => page.getByRole("heading", { name: "Qué recupera al cargar" });
const confirmLoad = (page) =>
  page.getByRole("alertdialog", { name: "Confirmar la carga" }).getByRole("button", { name: "Cargar" });
const next = (page) => button(page, "Siguiente canción");
const give = (page) => button(page, "Devolver el canal 1");
const restore = (page) =>
  page.getByRole("alertdialog", { name: "Confirmar" }).getByRole("button", { name: "Devolver" });
const copyName = (page) => page.getByRole("textbox", { name: "Nombre de la copia" });
const SONGS = [["Intro", 2], ["La balada", 3], ["El acústico", 4]];

/** Deja escrita la lista del concierto. */
async function setlist(page) {
  await section(page, "Herramientas").click();
  await tool(page, "Lista del concierto").click();
  await button(page, "Editar").click();
  for (const [name, scene] of SONGS) {
    await page.getByRole("textbox", { name: "Canción nueva" }).fill(name);
    await page.getByRole("combobox", { name: "Escena de la canción nueva" }).selectOption(`${scene}`);
    await button(page, "Añadir").click();
  }
  await button(page, "Listo").click();
}

async function screenshots(studio) {
  const page = await studio.connected();
  await section(page, "Escenas").click();
  await slot(page, "Bolo: rock").click();
  await page.waitForTimeout(800);
  await shot(page, "06-escenas", {
    height: 1000,
    marks: [
      { at: slot(page, "Bolo: rock"), x: 0.55, y: 0.5 },
      { at: button(page, "Cargar escena"), x: 0.98, y: 0.1 },
      { at: button(page, "Guardar aquí lo que suena"), x: 0.98, y: 0.1 },
      { at: scopeCard(page), x: 1.12, y: 0.5 },
    ],
  });
  await button(page, "Cargar escena").click();
  await confirmLoad(page).click();
  await page.waitForTimeout(1200);

  await setlist(page);
  // Su escena ya es la puesta: pasa a ella sin preguntar.
  await next(page).click();
  await page.waitForTimeout(600);
  await shot(page, "06-lista");

  await tool(page, "Qué ha cambiado").click();
  await button(page, "Comparar").click();
  await page.waitForTimeout(600);
  await shot(page, "06-cambios", { height: 900 });

  await tool(page, "Copias y registro").click();
  await page.waitForTimeout(1200);
  await shot(page, "06-copias", { height: 1150 });
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await setlist(page);
  await section(page, "Mezcla").click();
  await video.use(page);
  await video.title("Escenas y copias", "Guardar la mesa, cambiar de canción y volver atrás");

  await video.say("Una escena es una foto de la mesa, guardada dentro de la propia mesa.", 1);
  await video.click(section(page, "Escenas"));
  await video.say("Para guardar, eliges un hueco libre, le pones nombre y confirmas.", 1);
  await video.click(slot(page, "Vacía").first());
  await video.point(page.getByRole("textbox", { name: "Nombre" }));
  await page.getByRole("textbox", { name: "Nombre" }).fill("Prueba de sonido");
  await video.click(button(page, "Guardar aquí lo que suena"));
  await video.click(button(page, "Guardar «Prueba de sonido»"));

  await video.say("Antes de cargar otra, mira qué recupera. Puedes no tocar las escuchas.", 1);
  await video.click(slot(page, "Baladas"));
  await video.click(button(page, "Sin tocar escuchas"));
  await video.click(button(page, "Cargar escena"));
  await video.wait(1);
  await video.click(confirmLoad(page));
  await video.wait(1.5);

  await video.say("En el concierto, la lista pone la escena de cada canción con un botón.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "Lista del concierto"));
  await video.click(next(page));
  await video.wait(1);
  await video.click(confirmLoad(page));
  await video.wait(2);

  await video.say("«Qué ha cambiado» compara la mesa con la escena y devuelve lo que quieras.", 1);
  await video.click(tool(page, "Qué ha cambiado"));
  await video.click(button(page, "Comparar"));
  await video.wait(2);
  await video.click(give(page));
  await video.wait(1);
  if (await restore(page).isVisible()) await video.click(restore(page));
  await video.wait(1.5);

  await video.say("Las copias se guardan en tu ordenador: la red de seguridad por si algo falla.", 1);
  await video.click(tool(page, "Copias y registro"));
  await video.point(copyName(page));
  await copyName(page).fill("Sala Sol, prueba");
  await video.click(button(page, "Guardar copia"));
  await video.wait(2);
  await video.say("Debajo, el registro dice quién ha tocado qué: tú, un móvil u otra app.", 1);
  const journal = page.getByRole("heading", { name: "Quién ha tocado qué" });
  await journal.evaluate((node) => node.scrollIntoView({ block: "start", behavior: "instant" }));
  await video.wait(4);
  const out = await video.save("06-escenas");
  await page.context().close();
  return out;
}

export default { screenshots, film };
