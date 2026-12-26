// Tema 7, primera parte: las herramientas de antes de tocar.
import { button, recorder, section, shot } from "../studio.mjs";

const tool = (page, name) =>
  page.getByRole("navigation", { name: "Herramientas" }).getByRole("button", { name, exact: true });
const plugged = (page, n) => page.getByRole("textbox", { name: `Qué se conecta en la entrada ${n}`, exact: true });
const listenTo = (page) => page.getByRole("combobox", { name: "Escuchar" });
const watch = (page) => page.getByRole("button", { name: /^(Vigilar ahora|Vigilando ahora)$/ });
const cut = (page) => button(page, "Cortar 3 dB");
const channel = (page, name) => page.getByRole("combobox", { name });
const clashed = (page) => page.getByText("Chocan sobre todo cerca de");
const proposal = (page) => page.getByRole("heading", { name: "EQ propuesta" });
const virtual = (page) => page.getByRole("button", { name: /^Todos los canales desde el ordenador/ });
const PLUGS = ["Micro SM58", "Micro SM58", "Caja de inyección", "Cable jack", "Salida del ampli"];

async function open(page, name) {
  await section(page, "Herramientas").click();
  await tool(page, name).click();
}

async function sheet(page) {
  for (const [i, what] of PLUGS.entries()) await plugged(page, i + 1).fill(what);
  await page.getByRole("textbox", { name: "Título de la hoja" }).fill("Sala Sol, sábado");
}

/** El bombo contra el bajo, que es donde chocan. */
async function pick(page) {
  await channel(page, "Primer canal").selectOption("ch7");
  await channel(page, "Segundo canal").selectOption("ch5");
}

async function screenshots(studio) {
  const page = await studio.connected();

  await open(page, "Hoja de escenario");
  await sheet(page);
  await page.waitForTimeout(600);
  await shot(page, "07-hoja", { height: 920 });

  await tool(page, "Ganancias guiadas").click();
  await page.waitForTimeout(2500);
  await shot(page, "07-ganancias");

  await tool(page, "Detector de acoples").click();
  await listenTo(page).selectOption("bus1");
  await watch(page).click();
  await cut(page).waitFor();
  await page.waitForTimeout(600);
  await shot(page, "07-acoples", { height: 1000 });
  await watch(page).click();

  await tool(page, "Choques de frecuencias").click();
  await pick(page);
  await button(page, "Medir").click();
  await clashed(page).waitFor({ timeout: 30_000 });
  await shot(page, "07-choques", { height: 800 });

  await tool(page, "Auto EQ de sala").click();
  await button(page, "Empezar medición").click();
  await proposal(page).waitFor({ timeout: 30_000 });
  await shot(page, "07-autoeq", { height: 1150 });
  await button(page, "Descartar").click();

  await tool(page, "Prueba sin músicos").click();
  await page.waitForTimeout(800);
  await shot(page, "07-prueba");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await video.use(page);
  await video.title("Antes de tocar", "Las herramientas para montar y probar el sonido");

  await video.say("Las herramientas están ordenadas por momentos. Empecemos por el montaje.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(tool(page, "Hoja de escenario"));
  await video.say("La hoja de escenario: apuntas qué va en cada entrada y la guardas en PDF.", 1);
  await video.point(plugged(page, 1));
  await sheet(page);
  await video.wait(2.5);

  await video.say("Ganancias guiadas: cada músico toca fuerte y la app propone su ganancia.", 1);
  await video.click(tool(page, "Ganancias guiadas"));
  await video.wait(2.5);
  await video.click(button(page, "Aplicar todas"));
  await video.wait(3);

  await video.say("Antes de abrir los monitores, el detector de acoples te dice qué pita.", 1);
  await video.click(tool(page, "Detector de acoples"));
  await video.point(listenTo(page));
  await listenTo(page).selectOption("bus1");
  await video.click(watch(page));
  await video.wait(2);
  await video.say("Con un toque corta esa frecuencia, solo un poco y sin tocar lo demás.", 1);
  await video.click(cut(page));
  await video.wait(3);
  await video.click(watch(page));

  await video.say("Si dos instrumentos se tapan, «Choques de frecuencias» enseña dónde.", 1);
  await video.click(tool(page, "Choques de frecuencias"));
  await pick(page);
  await video.click(button(page, "Medir"));
  await video.wait(2);
  await clashed(page).waitFor({ timeout: 30_000 });
  await video.wait(3);

  await video.say("Auto EQ mide la sala con ruido rosa y te enseña la corrección antes de ponerla.", 1);
  await video.click(tool(page, "Auto EQ de sala"));
  await video.click(button(page, "Empezar medición"));
  await video.wait(2);
  await proposal(page).waitFor({ timeout: 30_000 });
  await proposal(page).evaluate((node) => node.scrollIntoView({ block: "start", behavior: "instant" }));
  await video.wait(3);

  await video.say("Y con una grabación del ensayo, puedes ajustar la mezcla sin músicos.", 1);
  await video.click(tool(page, "Prueba sin músicos"));
  await video.point(virtual(page));
  await video.wait(3);
  const out = await video.save("07-preparar");
  await page.context().close();
  return out;
}

export default { screenshots, film };
