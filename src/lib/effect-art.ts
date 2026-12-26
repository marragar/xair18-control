// Spec 179: un dibujo por efecto, propio, que recuerda al equipo en el que se
// inspira o a lo que hace. Sin logotipos ni marcas. SVG de 124 x 56; los colores
// son los del cacharro y no cambian con el tema.

const INK = "#0c0f12";
const CREAM = "#e9dfc3";
const SILVER = "#c3c8cc";
const STEEL = "#5d646b";
const DARK = "#1d2126";
const BLUE = "#4d6e8c";
const WOOD = "#8a5a2e";
const GOLD = "#d9a441";
const GREEN = "#5fd38d";
const AMBER = "#f0b53c";
const RED = "#e5555c";
const SKY = "#6cc4e8";
const WHITE = "#f4f6f8";

const rect = (x: number, y: number, w: number, h: number, fill: string, rx = 1.5, more = "") =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${rx}" fill="${fill}" ${more}/>`;
const dot = (x: number, y: number, r: number, fill: string, more = "") =>
  `<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}" ${more}/>`;
const path = (d: string, stroke: string, width = 1.5, fill = "none", more = "") =>
  `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" ${more}/>`;
const text = (x: number, y: number, value: string, size = 6, fill = WHITE) =>
  `<text x="${x}" y="${y}" font-size="${size}" font-weight="600" text-anchor="middle" fill="${fill}">${value}</text>`;

/** Un mando visto de frente, girado `turn` grados desde arriba. */
function knob(x: number, y: number, r: number, turn = -40, body = INK, mark = WHITE): string {
  const a = ((turn - 90) * Math.PI) / 180;
  const tip = `${(x + Math.cos(a) * r).toFixed(1)} ${(y + Math.sin(a) * r).toFixed(1)}`;
  return dot(x, y, r, body) + path(`M${x} ${y}L${tip}`, mark, 1.2);
}

/** Un vumetro de aguja. */
function meter(x: number, y: number, w: number, h: number, turn = -25): string {
  const cx = x + w / 2;
  const base = y + h - 2;
  const a = ((turn - 90) * Math.PI) / 180;
  const long = h - 5;
  const tip = `${(cx + Math.cos(a) * long).toFixed(1)} ${(base + Math.sin(a) * long).toFixed(1)}`;
  return (
    rect(x, y, w, h, CREAM) +
    path(`M${x + 3} ${y + h * 0.55}Q${cx} ${y - 1} ${x + w - 3} ${y + h * 0.55}`, STEEL, 0.8) +
    path(`M${cx} ${base}L${tip}`, INK, 0.9) +
    dot(cx, base, 1.2, INK)
  );
}

/** Un aparato de rack, con sus cuatro tornillos. */
function rack(face: string): string {
  return (
    rect(5, 9, 114, 38, face, 2) +
    [8.5, 115.5].map((x) => dot(x, 13, 1.1, INK) + dot(x, 43, 1.1, INK)).join("")
  );
}

/** Barras sobre una linea: `heights` de 0 a 1. */
function bars(x: number, y: number, step: number, heights: number[], fill: string, w = 2.4): string {
  return heights.map((h, i) => rect(x + i * step, y - h * 30, w, h * 30, fill, 1)).join("");
}

/** Los deslizadores de un ecualizador grafico, con su curva si se pide. */
function graphic(curve: boolean): string {
  const at = [0.55, 0.35, 0.25, 0.4, 0.6, 0.7, 0.55, 0.4, 0.45, 0.65, 0.5];
  const x = (i: number) => 14 + i * 9.6;
  const y = (v: number) => 14 + v * 28;
  return (
    rack(DARK) +
    at.map((v, i) => path(`M${x(i)} 14V42`, STEEL, 1) + rect(x(i) - 2.6, y(v) - 2, 5.2, 4, SILVER, 1)).join("") +
    (curve ? path(at.map((v, i) => `${i ? "L" : "M"}${x(i)} ${y(v)}`).join(""), GREEN, 1.4) : "")
  );
}

/** El EQ pasivo de epoca: frontal azul, mandos grandes y piloto. */
function passive(knobs: number[]): string {
  return (
    rack(BLUE) +
    knobs.map((turn, i) => {
      const x = 22 + i * (76 / (knobs.length - 1));
      return dot(x, 27, 9, "none", `stroke="${CREAM}" stroke-width="0.8" stroke-dasharray="1 2.6"`) +
        knob(x, 27, 6.5, turn);
    }).join("") +
    dot(110, 28, 3, RED) +
    text(60, 44, "EQ", 6, CREAM)
  );
}

/** Ondas de una cinta: dos bobinas y el dedo que frena una. */
function reels(x: number): string {
  const reel = (cx: number) =>
    dot(cx, 25, 12, SILVER) +
    dot(cx, 25, 3, INK) +
    [0, 120, 240].map((t) => knob(cx, 25, 8, t, "none", STEEL)).join("");
  return (
    reel(x) +
    reel(x + 30) +
    path(`M${x - 11} 31Q${x + 15} 52 ${x + 41} 31`, WOOD, 1.6) +
    path(`M${x + 38} 6L${x + 34} 14`, CREAM, 5)
  );
}

const echoes = (x: number, heights: number[], fill = SKY) => bars(x, 43, 8, heights, fill, 3.4);
const room = (x: number, colour = SILVER) =>
  path(`M${x} 48V18L${x + 14} 9H${x + 38}L${x + 52} 18V48`, colour, 1.4) +
  path(`M${x} 48L${x + 14} 36H${x + 38}L${x + 52} 48M${x + 14} 36V9M${x + 38} 36V9`, colour, 0.8);
const arcs = (x: number, y: number, colour: string) =>
  [7, 13, 19].map((r) => path(`M${x} ${y - r}A${r} ${r} 0 0 1 ${x} ${y + r}`, colour, 1.3)).join("");
const sine = (y: number, amp: number, colour: string, phase = 0, from = 8, to = 116) => {
  let d = "";
  for (let x = from; x <= to; x += 3) {
    d += `${x === from ? "M" : "L"}${x} ${(y + Math.sin(x / 9 + phase) * amp).toFixed(1)}`;
  }
  return path(d, colour, 1.5);
};

/** Una placa colgada de su bastidor con muelles. */
function plate(sheet: string): string {
  const spring = (x: number, y: number) => path(`M${x} ${y}l3 1.5l-4 2l4 2l-3 1.5`, SILVER, 0.9);
  return (
    path("M16 50V6H108V50", STEEL, 2.5) +
    spring(27, 7) +
    spring(97, 7) +
    rect(24, 14, 76, 33, sheet, 1) +
    path("M32 40Q52 22 66 31T92 22", WHITE, 1, "none", 'opacity="0.6"')
  );
}

const half = (left: string, right: string) =>
  left + path("M62 24V34M57 29H67", WHITE, 2) + right;
/** La mitad de reverb de camara de los combinados. */
const CHAMBER_HALF = arcs(80, 28, AMBER) + rect(73, 24, 7, 8, AMBER);
const smallEchoes = echoes(12, [1, 0.7, 0.5, 0.35, 0.22]);
const smallChorus = [0, 1.6, 3.2].map((p, i) => sine(28, 11, [SKY, GREEN, WHITE][i] ?? SKY, p, 8, 50)).join("");

type Art = () => string;

const ART: [types: number[], draw: Art][] = [
  // Sala de conciertos: arco, escenario y butacas.
  [[0], () =>
    path("M12 48V26Q62 -6 112 26V48", CREAM, 1.6) +
    path("M26 48V30Q62 10 98 30V48", CREAM, 1) +
    rect(40, 31, 44, 7, WOOD) +
    [42, 47].map((y) => [...Array(9)].map((_, i) => dot(30 + i * 8, y, 2.2, RED)).join("")).join("")],
  [[1], () =>
    rect(10, 8, 104, 40, "none", 3, `stroke="${STEEL}" stroke-width="1.2" stroke-dasharray="3 3"`) +
    [6, 12, 18].map((r) => dot(62, 28, r, "none", `stroke="${SKY}" stroke-width="1.2" opacity="${1 - r / 26}"`)).join("") +
    dot(62, 28, 2.5, WHITE)],
  [[2], () => plate(GOLD)],
  [[3], () =>
    room(36) + rect(56, 22, 12, 14, WOOD, 1) + rect(78, 17, 7, 9, SKY, 1) + dot(65, 29, 1, CREAM)],
  // Camara de eco: un altavoz, paredes de piedra y un micro.
  [[4], () =>
    path("M8 50V8H116V50", STEEL, 3) +
    [14, 30, 46, 62, 78, 94].map((x) => path(`M${x} 8v5M${x + 8} 50v-5`, STEEL, 1)).join("") +
    rect(18, 22, 9, 12, SILVER) + path("M27 25L36 19V37L27 31Z", SILVER, 1, SILVER) +
    arcs(40, 28, AMBER) + dot(98, 24, 5, SILVER) + path("M98 29V44M92 44H104", SILVER, 2)],
  [[5], () => plate(SILVER)],
  // La caja de cuatro palancas.
  [[6], () =>
    rect(34, 24, 56, 25, CREAM, 6) +
    rect(40, 30, 44, 8, DARK) +
    [46, 57, 68, 79].map((x, i) =>
      path(`M${x} 24L${x + (i - 1.5) * 3} 9`, SILVER, 2.4) + dot(x + (i - 1.5) * 3, 9, 3.4, INK)).join("") +
    [44, 52, 60, 68, 76].map((x) => dot(x, 43, 1.8, STEEL)).join("")],
  [[7], () =>
    rack(GOLD) +
    rect(15, 17, 36, 14, INK) + text(33, 27, "1.8 s", 8, RED) +
    [...Array(8)].map((_, i) => rect(58 + (i % 4) * 13, 16 + Math.floor(i / 4) * 13, 10, 9, DARK)).join("") +
    text(33, 41, "ROOM", 6, INK)],
  // Reverb con puerta: se corta de golpe.
  [[8], () =>
    bars(12, 46, 6, [0.95, 0.9, 1, 0.92, 0.96, 0.9, 0.94, 0.9, 0.93, 0.9], SKY, 3.6) +
    rect(74, 7, 6, 42, AMBER) + path("M84 46H112", STEEL, 1.5) + dot(77, 28, 1.6, INK)],
  [[9], () =>
    bars(14, 46, 7, [0.08, 0.12, 0.17, 0.23, 0.3, 0.39, 0.5, 0.63, 0.79, 1], SKY, 4) +
    rect(86, 12, 6, 34, WHITE) + path("M112 14H98M103 9L97 14L103 19", AMBER, 1.8)],
  [[10], () =>
    text(12, 20, "L", 9) + text(12, 45, "R", 9) +
    [1, 0.7, 0.48, 0.3, 0.18].map((s, i) => dot(28 + i * 20, 17, 8 * s + 1, SKY)).join("") +
    [0.85, 0.6, 0.4, 0.25].map((s, i) => dot(38 + i * 20, 41, 8 * s + 1, GREEN)).join("")],
  [[11], () =>
    [1, 0.7, 0.45].map((h, i) => bars(30 + i * 30, 40, 0, [h], [SKY, GREEN, AMBER][i] ?? SKY, 10) +
      text(35 + i * 30, 50, `${i + 1}`, 8)).join("")],
  [[12], () =>
    [1, 0.55, 0.75, 0.4].map((h, i) => bars([18, 44, 63, 92][i] ?? 0, 40, 0, [h], [SKY, GREEN, AMBER, RED][i] ?? SKY, 10) +
      text([23, 49, 68, 97][i] ?? 0, 50, `${i + 1}`, 8)).join("")],
  [[13], () => sine(28, 15, SKY, 0) + sine(28, 15, GREEN, 0.8) + sine(28, 15, WHITE, 1.6)],
  [[14], () => reels(46)],
  // Muescas que se mueven.
  [[15], () =>
    [0, 1].map((k) =>
      path([...Array(3)].map((_, i) => {
        const x = 10 + i * 36 + k * 9;
        return `M${x} 18C${x + 10} 18 ${x + 12} 48 ${x + 16} 48S${x + 22} 18 ${x + 32} 18`;
      }).join(""), k ? GREEN : STEEL, 1.6)).join("")],
  // Cuatro botones de modo.
  [[16], () =>
    rack(DARK) +
    [0, 1, 2, 3].map((i) => rect(20 + i * 23, 17, 16, 16, i === 1 ? SILVER : CREAM, 2) +
      text(28 + i * 23, 43, `${i + 1}`, 8)).join("") + dot(51, 13, 1.6, RED)],
  // Panel de sintetizador con costados de madera.
  [[17], () =>
    rect(5, 9, 114, 38, DARK) + rect(5, 9, 9, 38, WOOD) + rect(110, 9, 9, 38, WOOD) +
    knob(30, 28, 10, -60, INK) + dot(30, 28, 12.5, "none", `stroke="${SILVER}" stroke-width="0.8"`) +
    path("M52 34H68C76 34 76 14 82 14S88 42 106 44", AMBER, 2)],
  // Mueble de altavoz giratorio.
  [[18], () =>
    rect(34, 4, 56, 49, WOOD, 3) +
    [9, 13, 17].map((y) => path(`M40 ${y}H84`, INK, 2)).join("") +
    rect(40, 22, 44, 27, INK, 2) +
    path("M52 34L62 38L72 34V44L62 40L52 44Z", SILVER, 1, SILVER) +
    path("M50 29Q62 23 74 29M70 25L75 29L69 31", CREAM, 1.3)],
  [[19], () =>
    bars(14, 40, 6, [0.2, 0.55, 0.8, 0.55, 0.2, 0.55, 0.8, 0.55, 0.2, 0.55, 0.8, 0.55, 0.2, 0.55, 0.8, 0.55], SKY) +
    path("M36 49H88M42 45L35 49L42 52M82 45L89 49L82 52", AMBER, 1.6)],
  // Pedal de octavas.
  [[20], () =>
    rect(34, 4, 56, 49, "#7a4a9c", 5) +
    knob(48, 17, 6) + knob(76, 17, 6, 50) +
    text(48, 32, "-1", 8) + text(76, 32, "-2", 8) +
    rect(46, 37, 32, 12, SILVER, 3) + dot(62, 9, 1.8, RED)],
  [[21], () => half(smallEchoes, CHAMBER_HALF)],
  [[22], () => half(smallChorus, CHAMBER_HALF)],
  [[23], () => half(`<g transform="translate(2 8) scale(0.72)">${reels(16)}</g>`, CHAMBER_HALF)],
  [[24], () => half(smallEchoes, [0, 1.6, 3.2].map((p, i) => sine(28, 11, [SKY, GREEN, WHITE][i] ?? SKY, p, 74, 116)).join(""))],
  [[25], () => half(smallEchoes, `<g transform="translate(66 8) scale(0.72)">${reels(16)}</g>`)],
  [[26], () => echoes(10, [1, 0.75, 0.55, 0.4]) + sine(28, 10, GREEN, 0, 42, 80) + arcs(92, 28, AMBER)],
  [[27, 28], () => graphic(false)],
  [[29, 30], () => graphic(true)],
  // Las eses que sobresalen, recortadas.
  [[31, 32], () =>
    sine(34, 7, STEEL) +
    path("M46 34L52 8L56 46L60 10L64 44L68 14L72 34", RED, 1.6) +
    path("M10 18H114", AMBER, 1.5, "none", 'stroke-dasharray="5 4"') + text(92, 14, "sss", 9, AMBER)],
  [[33, 34], () => passive([-70, 20, 60])],
  [[35, 36], () => passive([-30, 45, -60, 10])],
  [[37], () =>
    rack(SILVER) +
    knob(30, 26, 9, -50) + knob(62, 26, 9, 40) +
    text(30, 43, "ATAQUE", 5.5, INK) + text(62, 43, "COLA", 5.5, INK) +
    rect(80, 15, 30, 26, DARK) + path("M83 37L89 19Q93 33 107 36", GREEN, 1.6)],
  [[38], () =>
    path("M8 46L16 30L22 40L30 16H40L46 36L54 16H66L72 42L80 16H92L98 34L106 24L116 46", SKY, 1.6) +
    path("M8 15H116", RED, 2.5)],
  // Cinco bandas que reducen.
  [[39, 40], () =>
    rack(DARK) +
    [0.45, 0.7, 0.3, 0.55, 0.4].map((h, i) => rect(20 + i * 18, 14, 11, 28, INK) +
      rect(20 + i * 18, 14, 11, 28 * h, [RED, AMBER, GREEN, SKY, "#b08be0"][i] ?? SKY)).join("")],
  // Fairchild: dos vumetros grandes y muchos mandos.
  [[41, 42, 43], () =>
    rect(3, 3, 118, 50, "#8d9499", 2) +
    meter(10, 8, 44, 23) + meter(70, 8, 44, 23, 10) +
    [...Array(8)].map((_, i) => knob(14 + i * 13.7, 42, 4.6, -60 + i * 17)).join("")],
  // LA-2A: frontal plateado, vumetro al centro y dos mandos grandes.
  [[44, 45], () =>
    rack(SILVER) +
    knob(27, 28, 11, -35) + knob(97, 28, 11, 30) +
    meter(43, 14, 38, 26, -10)],
  // 1176: frontal negro, dos mandos, fila de botones y vumetro.
  [[46, 47], () =>
    rack(INK) + rect(5, 9, 114, 38, "none", 2, `stroke="${STEEL}"`) +
    knob(24, 28, 9, -30, SILVER, INK) + knob(47, 28, 9, 40, SILVER, INK) +
    [0, 1, 2, 3].map((i) => rect(62, 13 + i * 8, 8, 6, i === 1 ? SILVER : STEEL, 1)).join("") +
    meter(76, 14, 36, 26, 20)],
  [[48, 49], () =>
    rack(DARK) +
    [24, 44].map((x, i) => knob(x, 28, 7, i ? 30 : -40, SILVER, INK)).join("") +
    knob(68, 28, 12, 25, SILVER, INK) +
    path("M98 14L101 24L111 27L101 30L98 42L95 30L85 27L95 24Z", AMBER, 1, AMBER)],
  [[50, 51], () =>
    bars(16, 46, 9, [0.15, 0.2, 0.25, 0.3, 0.38, 0.5, 0.62, 0.76, 0.9], AMBER, 5) +
    path("M106 6L108 13L115 15L108 17L106 24L104 17L97 15L104 13Z", WHITE, 1, WHITE)],
  // Ancho estereo.
  [[52], () =>
    rect(8, 16, 18, 26, SILVER, 2) + rect(98, 16, 18, 26, SILVER, 2) +
    [17, 107].map((x) => dot(x, 34, 6, INK) + dot(x, 22, 2.5, INK)).join("") +
    path("M36 29H88M46 21L35 29L46 37M78 21L89 29L78 37", SKY, 2.4)],
  // Medidor de fase.
  [[53], () =>
    dot(62, 28, 24, INK, `stroke="${STEEL}" stroke-width="2"`) +
    path("M62 6V50M40 28H84", STEEL, 0.8) +
    path("M48 42C44 34 70 8 77 14S60 46 48 42ZM54 36C52 32 66 18 70 20S60 38 54 36Z", GREEN, 1.3) +
    text(24, 32, "L", 10) + text(100, 32, "R", 10)],
  [[54], () =>
    rack("#2c4a7a") +
    knob(34, 26, 9, -35, SILVER, INK) + knob(66, 26, 9, 45, SILVER, INK) +
    text(34, 43, "GRAVES", 5.5) + text(66, 43, "BRILLO", 5.5) +
    path("M86 34Q92 34 94 26T102 18T112 18", WHITE, 2)],
  // Pedal de ampli delante de una pantalla.
  [[55, 56], () =>
    rect(6, 4, 74, 49, DARK, 3, `stroke="${CREAM}" stroke-width="1.5"`) +
    [24, 62].map((x) => dot(x, 29, 14, "none", `stroke="${STEEL}" stroke-width="3"`) + dot(x, 29, 4, STEEL)).join("") +
    rect(62, 12, 54, 41, INK, 4, `stroke="${SILVER}" stroke-width="1.2"`) +
    [72, 83, 95, 106].map((x, i) => knob(x, 22, 4.4, -50 + i * 30, SILVER, INK)).join("") +
    text(89, 36, "AMP", 8, AMBER) + dot(89, 45, 5, SILVER)],
  // Una valvula encendida.
  [[57, 58], () =>
    path("M46 44V18Q46 4 62 4T78 18V44Z", SILVER, 1.4, "rgba(150,190,220,0.18)") +
    path("M55 40V20H69V40", STEEL, 1.6) +
    path("M57 34L60 26L62 32L64 26L67 34", AMBER, 2) +
    rect(43, 44, 38, 8, STEEL, 1) + path("M52 52v3M62 52v3M72 52v3", SILVER, 1.5) +
    arcs(92, 28, RED)],
  // Una nota que sube y baja.
  [[59, 60], () =>
    dot(56, 40, 7, WHITE) + path("M62.5 40V10Q70 14 76 22", WHITE, 2.4) +
    path("M30 42V14M23 21L30 13L37 21", GREEN, 2.4) +
    path("M96 14V42M89 35L96 43L103 35", AMBER, 2.4)],
];

const BY_TYPE = new Map(ART.flatMap(([types, draw]) => types.map((type) => [type, draw])));

/** El interior de un SVG de 124 x 56; "" si el algoritmo no existe. */
export function effectArt(type: number): string {
  const draw = BY_TYPE.get(type);
  return draw ? rect(0, 0, 124, 56, "#151a20", 5) + draw() : "";
}
