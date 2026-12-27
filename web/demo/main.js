// El orden importa: opciones, mesa simulada y despues la app.
import { isPhone } from "./options.js";
import "../../tools/manual/desk.js";
import "../../src/main.ts";

// La rueda baja la pagina que contiene la demo en vez de mover las tiras de lado.
addEventListener(
  "wheel",
  (e) => {
    if (!e.shiftKey && Math.abs(e.deltaY) > Math.abs(e.deltaX)) e.stopImmediatePropagation();
  },
  { capture: true, passive: true },
);

// Conecta sola y avisa a la pagina cuando ya se puede usar.
const waiting = setInterval(() => {
  if (document.querySelector("input[type=range]")) {
    clearInterval(waiting);
    setTimeout(() => parent.postMessage({ demo: "ready" }, location.origin), 250);
  } else if (!isPhone) {
    const connect = [...document.querySelectorAll("button")].find(
      (b) => b.textContent.trim() === "Conectar" && !b.disabled,
    );
    connect?.click();
  }
}, 120);
