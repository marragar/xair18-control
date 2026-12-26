// Tema 8, segunda parte y hoja de los musicos: lo que se ve en el movil.
import { button, knob, recorder, shot } from "../studio.mjs";

const own = (page) => page.getByRole("button", { name: "Más de mí", exact: true });
const level = (page, name) => knob(page, `${name} en el bus 1`);

async function screenshots(studio) {
  const page = await studio.phone();
  await page.waitForTimeout(1000);
  await shot(page, "08-movil");
  await button(page, "Avisar al técnico").click();
  await shot(page, "08-movil-avisar");
  await page.context().close();
}

async function film(studio) {
  const video = recorder({ phone: true });
  const page = await studio.phone();
  await video.use(page);
  await video.title("Tu escucha en el móvil", "Para músicos");

  await video.say("Escanea tu código: tu escucha se abre en el navegador.", 2.5);
  await video.say("«Más de mí» te sube a ti y baja un poco el resto.", 1);
  await video.click(own(page));
  await video.click(own(page));
  await video.say("«Menos de mí» hace lo contrario.", 1);
  await video.click(button(page, "Menos de mí"));
  await video.wait(1);
  await video.say("Este es el volumen de todo tu monitor, con su Mute.", 1);
  await video.point(knob(page, "Volumen del bus 1"));
  await video.wait(1.5);
  await video.say("Debajo, cuánto oyes cada cosa. Lo tuyo va primero.", 1);
  await video.drag(level(page, "Voz"), 0, -50);
  await video.say("Desliza cualquier barra para cambiarla.", 1);
  await video.drag(level(page, "Guitarra"), 0, 80);
  await video.wait(1);
  await video.say("Si algo va mal, pulsa «Avisar al técnico».", 1);
  await video.click(button(page, "Avisar al técnico"));
  await video.say("Elige qué pasa: no hace falta escribir.", 1);
  await video.click(button(page, "No me oigo"));
  await video.say("Cuando lo vea, desaparece. Si ya se arregló, pulsa «Ya está».", 1);
  await video.point(button(page, "Ya está"));
  await video.wait(2);
  await video.say("Solo tocas tu escucha: la mezcla de la sala no cambia.", 3);
  const out = await video.save("08-movil");
  await page.context().close();
  return out;
}

export default { screenshots, film };
