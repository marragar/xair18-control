// Tema 4: la escucha de cada monitor, copiarla, enlazarla y dejar el dispositivo
// a un musico.
import { button, knob, recorder, section, shot } from "../studio.mjs";

const TOOL = "Copiar y enlazar escuchas";
const who = (page, name) =>
  page.getByRole("group", { name: "Escucha" }).getByRole("button", { name });
const level = (page, name, bus = 1) => knob(page, `${name} en el bus ${bus}`);
const from = (page, name) =>
  page.getByRole("group", { name: "Desde" }).getByRole("button", { name });
const to = (page, name) =>
  page.getByRole("group", { name: "Hacia" }).getByRole("button", { name });
const tab = (page, name) => page.getByRole("button", { name, exact: true }).first();

/** Deja marcado que la voz es «lo suyo» de la escucha 1. */
async function markOwn(page) {
  await section(page, "Músicos").click();
  await page.getByRole("switch", { name: "Servir las escuchas" }).click();
  await button(page, "Voz").click();
}

async function copyScreen(page) {
  await section(page, "Herramientas").click();
  await button(page, TOOL).click();
}

async function screenshots(studio) {
  const page = await studio.connected();
  await section(page, "Escuchas").click();
  await page.waitForTimeout(1200);
  await shot(page, "04-escuchas", {
    marks: [
      { at: who(page, /Mon Voz/), x: 0.95, y: 0.15 },
      { at: button(page, "Mute bus 1"), x: 0.97, y: 0.12 },
      { at: level(page, "Voz"), x: 1.3, y: 0.1 },
      { at: button(page, "Bloquear en esta"), x: 0.95, y: 0.1 },
    ],
  });

  await section(page, "Canal").click();
  await tab(page, "Envíos").click();
  await page.waitForTimeout(1200);
  await shot(page, "04-envios-canal", { height: 900 });

  await copyScreen(page);
  await from(page, /Mon Voz/).click();
  await to(page, /Mon Coro/).click();
  await button(page, "Copiar una vez").click();
  await shot(page, "04-copiar", { height: 900 });
  await button(page, "Cancelar").click();

  await button(page, "Enlazar").click();
  await button(page, "Sí, hacerlo").click();
  await section(page, "Escuchas").click();
  await who(page, /Mon Coro/).click();
  await page.waitForTimeout(1200);
  await shot(page, "04-enlazada");
  await button(page, "Soltar").click();

  // Los musicos se marcan para la escucha elegida.
  await who(page, /Mon Voz/).click();
  await markOwn(page);
  await section(page, "Escuchas").click();
  await button(page, "Bloquear en esta").click();
  await page.waitForTimeout(1200);
  await shot(page, "04-bloqueada");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await markOwn(page);
  await section(page, "Mezcla").click();
  await video.use(page);
  await video.title("Monitores", "Lo que oye cada músico, copias y enlaces");

  await video.say("En «Escuchas» se ajusta lo que suena en cada monitor.", 1);
  await video.click(section(page, "Escuchas"));
  await video.say("A la izquierda eliges de quién es.", 1);
  await video.click(who(page, /Mon Guitarra/));
  await video.wait(1);
  await video.click(who(page, /Mon Voz/));
  await video.say("Cada barra es cuánto se oye un canal en ese monitor.", 1);
  await video.drag(level(page, "Voz"), 0, 70);
  await video.drag(level(page, "Guitarra"), 0, -50);
  await video.wait(1);
  await video.say("Arriba está el volumen del monitor entero, con su Mute.", 1);
  await video.point(knob(page, "Volumen del bus 1"));
  await video.wait(2);

  await video.say("Desde un canal ves cuánto manda a todos los monitores a la vez.", 1);
  await video.click(section(page, "Canal"));
  await video.click(tab(page, "Envíos"));
  await video.say("Con «Escuchas en pre fader», lo que muevas para la sala no los cambia.", 1);
  await video.click(button(page, "Escuchas en pre fader"));
  await video.wait(2);

  await video.say("Para montar un monitor parecido a otro, cópialo desde Herramientas.", 1);
  await video.click(section(page, "Herramientas"));
  await video.click(button(page, TOOL));
  await video.say("Elige desde dónde y hacia dónde, y pulsa «Copiar una vez».", 1);
  await video.click(from(page, /Mon Voz/));
  await video.click(to(page, /Mon Coro/));
  await video.click(button(page, "Copiar una vez"));
  await video.say("No se puede deshacer, por eso pregunta antes.", 1.5);
  await video.click(button(page, "Sí, hacerlo"));
  await video.say("La copia queda en mute: quítaselo cuando vayas a usarla.", 2);

  await video.say("Si deben ir siempre igual, enlázalos.", 1);
  await video.click(button(page, "Enlazar"));
  await video.click(button(page, "Sí, hacerlo"));
  await video.click(section(page, "Escuchas"));
  await video.click(who(page, /Mon Coro/));
  await video.say("El que sigue lo avisa arriba, y sus barras no se pueden mover.", 2.5);
  await video.click(button(page, "Soltar"));
  await video.wait(1);

  await video.say("Para dejar el dispositivo a un músico, bloquéalo en su escucha.", 1);
  await video.click(who(page, /Mon Voz/));
  await video.click(button(page, "Bloquear en esta"));
  await video.say("Ahí solo se toca esa escucha. «Más de mí» sube lo suyo y baja el resto.", 1.5);
  await video.click(button(page, "Más de mí"));
  await video.click(button(page, "Más de mí"));
  await video.wait(2);
  await video.say("Para salir, «Salir del bloqueo» y confirma.", 1);
  await video.click(button(page, "Salir del bloqueo"));
  await video.click(button(page, "Salir"));
  await video.wait(2);
  const out = await video.save("04-monitores");
  await page.context().close();
  return out;
}

export default { screenshots, film };
