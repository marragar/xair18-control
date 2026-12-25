// Tema 1: conectar con la mesa y conocer la pantalla principal.
import { recorder, shot } from "../studio.mjs";

const button = (page, name) => page.getByRole("button", { name, exact: true });
const section = (page, name) =>
  page.getByRole("navigation", { name: "Secciones" }).getByRole("button", { name, exact: true });
const knob = (page, label) => page.locator(`input[aria-label="${label}"] + .cap`);
const mixerName = (page) => page.getByTitle("Abrir la conexión");

async function screenshots(studio) {
  const page = await studio.app();
  await button(page, "Conectar").first().waitFor();
  await shot(page, "01-elegir-mesa", { height: 470 });

  await button(page, "Conectar").first().click();
  await page.getByRole("slider", { name: "Fader canal 1", exact: true }).waitFor();
  await page.waitForTimeout(1500);
  await shot(page, "01-mezcla", {
    marks: [
      { at: page.getByRole("navigation", { name: "Secciones" }), x: 0.95, y: 0.02 },
      { at: page.getByRole("group", { name: "Capa de tiras" }), x: 1, y: 1 },
      { at: button(page, "Abrir canal 1: Voz"), x: 1, y: 1 },
      { at: page.getByRole("complementary", { name: "Principal" }), x: 0, y: 0.45 },
      { at: mixerName(page), x: 1.06, y: 0.8 },
      { at: page.getByRole("button", { name: "Deshacer" }), x: 0, y: 0.9 },
    ],
  });
  await page.context().close();

  const lost = await studio.app({ found: false });
  await lost.getByText("No se encontró ninguna mesa.").waitFor();
  await lost.getByLabel("¿No aparece? Escribe su IP").fill("192.168.1.50");
  await shot(lost, "01-escribir-ip", { height: 440 });
  await lost.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.app();
  await button(page, "Conectar").first().waitFor();
  await video.use(page);
  await video.title("Primeros pasos", "Conectar con la mesa y conocer la pantalla");

  await video.say("El ordenador tiene que estar en la misma red que la mesa.");
  await video.say("Al abrirla, la aplicación busca la mesa sola.");
  await video.click(button(page, "Conectar").first());
  await page.getByRole("slider", { name: "Fader canal 1", exact: true }).waitFor();
  await video.use(page);

  await video.say("Cada columna es un canal, con su nombre y el color de la mesa.");
  await video.say("Mute silencia el canal. Púlsalo otra vez para que vuelva a sonar.", 1.5);
  await video.click(button(page, "Mute canal 2"));
  await video.wait(2);
  await video.click(button(page, "Mute canal 2"));
  await video.wait(1);
  await video.say("Arrastra el mando para subir o bajar el volumen.", 1.5);
  await video.drag(knob(page, "Fader canal 3"), 110);
  await video.wait(1);
  await video.say("¿Te has equivocado? «Deshacer» recupera lo anterior.", 1);
  await video.click(page.getByRole("button", { name: /^Deshacer/ }));
  await video.wait(2);
  await video.say("A la derecha, el fader principal: el volumen de todo.", 1);
  await video.point(knob(page, "Fader principal"));
  await video.wait(2);
  await video.say("Arriba a la izquierda, más capas: retornos, buses y grupos.", 1);
  await video.click(button(page, "Buses"));
  await video.wait(2);
  await video.click(button(page, "Entradas"));
  await video.say("En el menú de la izquierda están las demás pantallas.", 1);
  await video.point(section(page, "Escuchas"));
  await video.wait(1);
  await video.point(section(page, "Escenas"));
  await video.wait(1);
  await video.say("Para cambiar de mesa, toca su nombre.", 1);
  await video.click(mixerName(page));
  await video.wait(2);
  await video.click(button(page, "Volver"));
  await page.context().close();

  const lost = await studio.app({ found: false });
  await lost.getByText("No se encontró ninguna mesa.").waitFor();
  await video.use(lost);
  await video.say("Si la mesa no aparece, escribe su dirección IP.");
  const field = lost.getByLabel("¿No aparece? Escribe su IP");
  await video.click(field);
  await field.fill("192.168.1.50");
  await video.wait(1.5);
  await video.click(button(lost, "Conectar"));
  await lost.getByRole("slider", { name: "Fader canal 1", exact: true }).waitFor();
  await video.use(lost);
  await video.say("Y ya estás dentro.", 2.5);
  const out = await video.save("01-primeros-pasos");
  await lost.context().close();
  return out;
}

export default { screenshots, film };
