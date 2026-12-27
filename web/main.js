import "@fontsource/barlow-semi-condensed/latin-500.css";
import "@fontsource/barlow-semi-condensed/latin-600.css";
import "@fontsource/barlow-semi-condensed/latin-700.css";

const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
const clamp = (n) => Math.min(1, Math.max(0, n));

const calm = matchMedia("(prefers-reduced-motion: reduce)");
const failure = $(".failure");
const trip = $(".trip");
const desk = $("#desk");
const steps = $$(".steps li");
const marks = $$(".marks button");

/* La app de verdad ocupa el sitio de su captura: al pulsarla o, en el movil del
   musico, al llegar a ella. */
function openLive(box) {
  if ($("iframe", box)) return;
  const button = $("button", box);
  const frame = document.createElement("iframe");
  frame.title = `Demostración. ${$("img", box).alt}`;
  frame.src = box.dataset.src;
  if (button) {
    button.textContent = "Abriendo…";
    button.disabled = true;
  }
  const giveUp = setTimeout(() => {
    frame.remove();
    if (!button) return;
    button.textContent = "No se ha abierto. Probar otra vez";
    button.disabled = false;
  }, 20_000);
  addEventListener("message", function ready(e) {
    if (e.source !== frame.contentWindow || e.data?.demo !== "ready") return;
    removeEventListener("message", ready);
    clearTimeout(giveUp);
    box.classList.add("on");
    if (box !== desk) return;
    $(".hint").textContent =
      "Es la aplicación de verdad con una mesa simulada: mueve faders, silencia un canal o entra en Herramientas.";
    frame.focus({ preventScroll: true });
    measure();
  });
  box.append(frame);
}
for (const box of $$(".live")) {
  new ResizeObserver(() =>
    box.style.setProperty("--fit", box.clientWidth / Number(box.dataset.width)),
  ).observe(box);
  if ("auto" in box.dataset) {
    const near = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return;
        near.disconnect();
        openLive(box);
      },
      { rootMargin: "300px" },
    );
    near.observe(box);
  } else box.addEventListener("click", () => openLive(box));
}

/* Secciones fijadas: el scroll o un clic eligen el paso. */
const top = (section) => section.getBoundingClientRect().top;
const progress = (section) => clamp(-top(section) / (section.offsetHeight - innerHeight));
const goTo = (section, p) =>
  scrollTo({ top: top(section) + scrollY + p * (section.offsetHeight - innerHeight), behavior: "smooth" });

function showStep(current) {
  if (failure.dataset.step === String(current)) return;
  failure.dataset.step = current;
  steps.forEach((step, i) => {
    step.classList.toggle("on", i === current);
    $("button", step).setAttribute("aria-expanded", i === current);
  });
}
steps.forEach((step, i) =>
  $("button", step).addEventListener("click", () =>
    calm.matches ? showStep(i) : goTo(failure, (i + 0.5) / steps.length),
  ),
);
marks.forEach((mark, i) => mark.addEventListener("click", () => goTo(trip, i / (marks.length - 1))));

let queued = false;
function measure() {
  queued = false;
  const flat = calm.matches || desk.classList.contains("on");
  $(".flight").style.setProperty("--flat", flat ? 1 : Math.min(1, 0.55 + scrollY / 420).toFixed(3));
  if (calm.matches) return;
  showStep(Math.min(steps.length - 1, Math.floor(progress(failure) * steps.length)));
  const p = progress(trip);
  trip.style.setProperty("--p", p.toFixed(4));
  const current = Math.round(p * (marks.length - 1));
  marks.forEach((mark, i) => {
    mark.classList.toggle("on", i === current);
    if (i === current) mark.setAttribute("aria-current", "true");
    else mark.removeAttribute("aria-current");
  });
}
const queue = () => {
  if (!queued) {
    queued = true;
    requestAnimationFrame(measure);
  }
};
function setMotion() {
  document.documentElement.classList.toggle("motion", !calm.matches);
  if (calm.matches) showStep(0);
  measure();
}
addEventListener("scroll", queue, { passive: true });
addEventListener("resize", queue);
calm.addEventListener("change", setMotion);
setMotion();

/* Con el teclado, la tarjeta enfocada no se mueve sola: se lleva el scroll a ella. */
$(".rail").addEventListener("keydown", (e) => {
  const way = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  if (!way || calm.matches) return;
  e.preventDefault();
  const last = marks.length - 1;
  goTo(trip, clamp((Math.round(progress(trip) * last) + way) / last));
});

/* Herramientas: tres momentos y, en cada uno, un desplegable abierto cada vez. */
const tabs = $$(".tabs button");
const groups = $$(".group");
function showGroup(id) {
  tabs.forEach((tab) => tab.setAttribute("aria-pressed", tab.dataset.group === id));
  groups.forEach((group) => (group.hidden = group.dataset.group !== id));
}
tabs.forEach((tab) => tab.addEventListener("click", () => showGroup(tab.dataset.group)));
showGroup("0");

for (const group of groups) {
  const rows = $$("article", group);
  rows.forEach((row) => {
    const button = $("button", row);
    button.addEventListener("click", () => {
      const open = !row.classList.contains("on");
      const before = button.getBoundingClientRect().top;
      const end = performance.now() + 460;
      rows.forEach((other) => {
        const on = other === row && open;
        other.classList.toggle("on", on);
        $("button", other).setAttribute("aria-expanded", on);
      });
      // Lo pulsado no se mueve mientras se cierra el de arriba.
      (function hold() {
        scrollBy({ top: button.getBoundingClientRect().top - before, behavior: "instant" });
        if (performance.now() < end) requestAnimationFrame(hold);
      })();
    });
  });
}
