// Tema 8, primera parte: servir las escuchas y decidir que puede tocar cada musico.
import { button, recorder, section, shot } from "../studio.mjs";

const who = (page, name) =>
  page.getByRole("group", { name: "Escucha" }).getByRole("button", { name });
const serve = (page) => page.getByRole("switch", { name: "Servir las escuchas" });
const qr = (page) => page.getByRole("img", { name: /^Código QR/ });
const master = (page) => page.getByRole("switch", { name: "Puede tocar su volumen general" });
const join = (page, bus) => page.evaluate((bus) => window.__desk.join(bus), bus);
const warn = (page) => page.evaluate(() => window.__desk.notice(1, "cant_hear"));

async function screenshots(studio) {
  const page = await studio.connected();
  await section(page, "Músicos").click();
  await button(page, "Voz").click();
  await serve(page).click();
  await qr(page).waitFor();
  await page.waitForTimeout(600);
  await shot(page, "08-servir", {
    marks: [
      { at: serve(page), x: 0, y: 0.2 },
      { at: who(page, /Mon Voz/), x: 0.95, y: 0.15 },
      { at: qr(page), x: 1.02, y: 0.02 },
      { at: button(page, "Voz"), x: 1, y: 0 },
    ],
  });

  await join(page, 1);
  await master(page).waitFor();
  await master(page).scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  await shot(page, "08-permisos", { height: 900 });

  // Con el movil ya visto, la campana ensena solo el aviso.
  await warn(page);
  await page.getByRole("button", { name: "Visto", exact: true }).waitFor();
  await page.getByRole("button", { name: "Visto", exact: true }).scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  await shot(page, "08-aviso");
  await page.context().close();
}

async function film(studio) {
  const video = recorder();
  const page = await studio.connected();
  await video.use(page);
  await video.title("Músicos desde el móvil", "Cada músico ajusta su escucha desde su teléfono");

  await video.say("En «Músicos», enciende «Servir las escuchas».", 1);
  await video.click(section(page, "Músicos"));
  await video.click(serve(page));
  await video.say("Cada monitor tiene su código QR: el músico lo escanea, sin instalar nada.", 1);
  await video.point(qr(page));
  await video.wait(2);
  await video.say("Elige otro monitor y verás el suyo.", 1);
  await video.click(who(page, /Mon Guitarra/));
  await video.wait(1);
  await video.click(who(page, /Mon Voz/));
  await video.say("En «Lo suyo», marca sus canales: es lo que sube su botón «Más de mí».", 1);
  await video.click(button(page, "Voz"));
  await video.wait(1);

  await video.say("Cuando entra un móvil, aparece debajo y lo avisa la campana.", 0.5);
  await join(page, 1);
  await master(page).waitFor();
  await video.point(master(page));
  await video.wait(1.5);
  await video.say("Puedes quitarle el volumen general, y poner tope a cuánto sube cada canal.", 1);
  await video.click(master(page));
  await video.click(button(page, "−6 dB"));
  await video.wait(1);
  await video.say("«Pausar» lo deja fuera un rato. «Quitar acceso», del todo.", 1);
  await video.point(button(page, "Pausar"));
  await video.wait(1);
  await video.point(button(page, "Quitar acceso"));
  await video.wait(1);

  await video.say("Si un músico avisa, lo ves arriba estés donde estés.", 1);
  await video.click(section(page, "Mezcla"));
  await warn(page);
  await video.wait(3);
  await video.say("En «Músicos» vas a su escucha y, cuando esté resuelto, pulsas «Visto».", 1);
  await video.click(section(page, "Músicos"));
  await video.click(button(page, "Ir a su escucha"));
  await video.wait(2);
  await video.click(section(page, "Músicos"));
  await video.click(button(page, "Visto"));
  await video.wait(1);
  await video.say("Deja la app abierta: los móviles hablan con ella, no con la mesa.", 2.5);
  const out = await video.save("08-invitar");
  await page.context().close();
  return out;
}

export default { screenshots, film };
