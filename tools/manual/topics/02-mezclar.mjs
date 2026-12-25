// Tema 2: volumenes, silencios, panorama, mover varios y grupos.
import { button, knob, recorder, shot } from "../studio.mjs";

const fader = (page, n) => knob(page, `Fader canal ${n}`);
const layer = (page, name) =>
  page.getByRole("group", { name: "Capa de tiras" }).getByRole("button", { name, exact: true });
const sendTo = (page, name) =>
  page.getByRole("group", { name: "Qué mueven los faders" }).getByRole("button", { name, exact: true });
const choice = (page, name) =>
  page.getByRole("dialog").getByRole("group", { name: "Canales" }).getByRole("button", { name });
const PICKED = ["Elegir canal 7: Bombo", "Elegir canal 8: Caja", "Elegir canal 9: Charles"];
const DRUMS = [/Bombo/, /Caja/, /Charles/, /Tom$/];

async function screenshots(studio) {
  const page = await studio.connected();
  await button(page, "Solo canal 1").click();
  await button(page, "Mute canal 2").click();
  await page.waitForTimeout(1500);
  await shot(page, "02-tiras", {
    marks: [
      { at: fader(page, 3), x: 1.1, y: 0 },
      { at: page.getByRole("meter", { name: "Nivel canal 4" }), x: 0, y: 0.95 },
      { at: button(page, "Solo canal 1"), x: 0.95, y: 0.1 },
      { at: button(page, "Mute canal 2"), x: 0.95, y: 0.1 },
      { at: page.getByRole("button", { name: /^Quitar solos/ }), x: 0, y: 0.9 },
    ],
  });
  await button(page, "Solo canal 1").click();
  await button(page, "Mute canal 2").click();

  await button(page, "Ver panorama").click();
  await page.waitForTimeout(800);
  await shot(page, "02-panorama", { height: 900 });
  await button(page, "Ocultar panorama").click();

  await button(page, "Elegir varios").click();
  for (const name of PICKED) await button(page, name).click();
  await page.waitForTimeout(800);
  await shot(page, "02-varios");
  await button(page, "Soltar").click();

  await layer(page, "Grupos").click();
  await button(page, "Nuevo grupo").click();
  const name = page.getByRole("dialog").getByLabel("Nombre");
  await name.fill("Batería");
  await name.blur();
  for (const drum of DRUMS) await choice(page, drum).click();
  await shot(page, "02-grupo-editar");
  await button(page, "Listo").click();
  await page.waitForTimeout(500);
  await shot(page, "02-grupos");

  await layer(page, "Entradas").click();
  await sendTo(page, "B1").click();
  await page.waitForTimeout(1200);
  await shot(page, "02-envios");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await video.use(page);
  await video.title("Mezclar", "Volumen, silencios, panorama y grupos");

  await video.say("Arrastra el mando de un canal para cambiar su volumen.", 1.5);
  await video.drag(fader(page, 3), 100);
  await video.wait(1);
  await video.say("Toca dos veces el mando para dejarlo en cero.", 1.5);
  await video.doubleClick(fader(page, 3));
  await video.wait(1);
  await video.say("Mute silencia el canal. Otro toque y vuelve.", 1);
  await video.click(button(page, "Mute canal 2"));
  await video.wait(1.5);
  await video.click(button(page, "Mute canal 2"));
  await video.say("Con Solo escuchas un canal por los auriculares, sin cambiar la sala.", 1);
  await video.click(button(page, "Solo canal 1"));
  await video.wait(2);
  await video.say("«Quitar solos», arriba, los apaga todos de golpe.", 1);
  await video.click(page.getByRole("button", { name: /^Quitar solos/ }));
  await video.wait(1);

  await video.say("El panorama reparte cada canal entre la izquierda y la derecha.", 1);
  await video.drag(page.getByRole("slider", { name: "Panorama canal 5" }), 0, -15);
  await video.wait(1);
  await video.say("«Ver panorama» los enseña todos juntos, y se pueden arrastrar.", 1);
  await video.click(button(page, "Ver panorama"));
  await video.wait(1);
  await video.drag(page.getByRole("slider", { name: "Panorama de Voz" }), 0, -130);
  await video.wait(1.5);
  await video.click(button(page, "Ocultar panorama"));

  await video.say("Para mover varios a la vez, pulsa «Elegir varios» y toca sus nombres.", 1);
  await video.click(button(page, "Elegir varios"));
  for (const name of PICKED) await video.click(button(page, name));
  await video.say("Mueve uno y se mueven todos. Al soltarlo, dejan de ir juntos.", 1.5);
  await video.drag(fader(page, 8), 90);
  await video.wait(2);

  await video.say("Si siempre van juntos, haz un grupo.", 1);
  await video.click(layer(page, "Grupos"));
  await video.click(button(page, "Nuevo grupo"));
  const name = page.getByRole("dialog").getByLabel("Nombre");
  await video.click(name);
  await name.fill("Batería");
  await name.blur();
  await video.wait(0.5);
  await video.say("Ponle nombre y elige sus canales.", 1);
  for (const drum of DRUMS) await video.click(choice(page, drum));
  await video.click(button(page, "Listo"));
  await video.say("Un solo mando sube o baja la batería sin perder el equilibrio.", 1.5);
  await video.drag(knob(page, "Nivel del grupo Batería"), 90);
  await video.wait(1);
  await video.say("El grupo tiene también su Mute y su Solo.", 1);
  await video.click(button(page, "Mute grupo Batería"));
  await video.wait(1);
  await video.click(button(page, "Mute grupo Batería"));
  await video.click(layer(page, "Entradas"));

  await video.say("Los mismos mandos sirven para los monitores. Elige B1.", 1);
  await video.click(sendTo(page, "B1"));
  await video.say("Ahora cada mando es cuánto oye ese monitor de cada canal.", 1.5);
  await video.drag(knob(page, "Envío de canal 1 al bus 1"), -70);
  await video.wait(1);
  await video.say("Vuelve a LR para seguir con la mezcla de la sala.", 1);
  await video.click(button(page, "Volver a LR"));
  await video.wait(2);
  const out = await video.save("02-mezclar");
  await page.context().close();
  return out;
}

export default { screenshots, film };
