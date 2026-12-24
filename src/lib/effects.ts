// Spec 036: los algoritmos que puede cargar un procesador, en el orden de la
// mesa (docs/knowledge/protocol/effects.md), y sus familias segun la maqueta.

const LIST = `Hall reverb*12|Ambience*10|Rich plate*16|Room*16|Chamber*16|Plate*12
Vintage reverb*10|Vintage room*13|Gated reverb*10|Reverse reverb*9|Stereo delay*12
3-tap delay*15|4-tap delay*15|Stereo chorus*11|Stereo flanger*12|Stereo phaser*12
Dimensional chorus*7|Mood filter*14|Rotary speaker*8|Tremolo / panner*9|Sub octaver*10
Delay / chamber*12|Chorus / chamber*12|Flanger / chamber*12|Delay / chorus*12
Delay / flanger*12|Modulation delay*13|Dual graphic EQ*64|Stereo graphic EQ*32
Dual TruEQ*64|Stereo TruEQ*32|Dual de-esser*6|Stereo de-esser*6|Stereo program EQ*11
Dual program EQ*22|Stereo midrange EQ*9|Dual midrange EQ*18|Wave designer*6
Precision limiter*8|Stereo combinator*29|Dual combinator*58|Stereo fair compressor*7
M/S fair compressor*14|Dual fair compressor*14|Stereo leisure compressor*5
Dual leisure compressor*10|Stereo ultimo compressor*6|Dual ultimo compressor*12
Dual enhancer*18|Stereo enhancer*9|Dual exciter*14|Stereo exciter*7|Stereo imager*7
Edison EX1*8|Sound maxer*8|Dual guitar amp*18|Stereo guitar amp*9|Dual tube stage*20
Stereo tube stage*10|Dual pitch*12|Stereo pitch*6`;

/** La posicion es el numero de la mesa. */
export const EFFECTS = LIST.split(/[|\n]/).map((entry, type) => {
  const [name, params] = entry.split("*");
  return { type, name, params: Number(params) };
});

export interface Family {
  name: string;
  hint: string;
  types: number[];
}

export const FAMILIES: Family[] = [
  { name: "Reverb", hint: "Espacio: salas, placas y halls", types: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] },
  { name: "Delay", hint: "Ecos y repeticiones", types: [10, 11, 12, 26] },
  {
    name: "Modulación",
    hint: "Movimiento: chorus, flanger, phaser",
    types: [13, 14, 15, 16, 17, 18, 19],
  },
  { name: "Combinados", hint: "Dos efectos en un solo hueco", types: [21, 22, 23, 24, 25] },
  { name: "EQ", hint: "Gráficos y de época, para insertar", types: [27, 28, 29, 30, 33, 34, 35, 36] },
  {
    name: "Dinámica",
    hint: "Compresores, limitadores y de-essers",
    types: [31, 32, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47],
  },
  { name: "Color", hint: "Brillo, armónicos y anchura", types: [48, 49, 50, 51, 52, 53, 54] },
  { name: "Amplis y válvulas", hint: "Saturación y pantallas", types: [55, 56, 57, 58] },
  { name: "Tono", hint: "Octavador y afinación", types: [20, 59, 60] },
];

export function familyOf(type: number): string {
  return FAMILIES.find((f) => f.types.includes(type))?.name ?? "";
}

/** Las barras de reverbs, delays y combinados: altura en cada uno de 24 huecos. */
function bar(family: string, type: number, x: number): number {
  const z = type % 5;
  if (family === "Reverb") {
    return 44 * Math.exp(-x / (4 + z * 2)) * (0.75 + 0.25 * Math.sin(x * 2.1 + type));
  }
  if (family === "Delay") return x % (3 + (z % 3)) ? 0 : 44 * Math.exp(-x / 12);
  if (family === "Dinámica") {
    return Math.min(20 + z * 4, 8 + 34 * Math.abs(Math.sin(x * 0.7 + type)));
  }
  if (family === "EQ") return 24 + 14 * Math.sin(x * 0.42 + type);
  if (family === "Combinados") {
    return x < 12 ? 40 * Math.exp(-(x % 4) / 1.3) : 40 * Math.exp(-(x - 12) / 6);
  }
  return 0;
}

/** Dibujo de cada algoritmo, como en la maqueta: un trazo SVG de 124 x 56. */
export function effectDrawing(type: number): string {
  const family = familyOf(type);
  let path = "";
  for (let x = 0; x < 24; x++) {
    const height = bar(family, type, x);
    const top = (28 - height / 2).toFixed(1);
    if (height) path += `M${4 + x * 5} ${(28 + height / 2).toFixed(1)}V${top}`;
  }
  if (path) return path;
  // El resto se dibuja como una onda.
  for (let x = 0; x <= 58; x++) {
    const a = (x / 58) * Math.PI * (4 + (type % 5));
    let v = Math.max(-13, Math.min(13, 26 * Math.sin(a)));
    if (family === "Modulación") v = Math.sin(a) * (10 + 8 * Math.sin(a / 4));
    if (family === "Tono") v = 14 * Math.sin(a * (x > 29 ? 2 : 1));
    if (family === "Color") v = 9 * Math.sin(a) + 7 * Math.sin(a * 3);
    path += `${x ? "L" : "M"}${3 + x * 2} ${(28 - v).toFixed(1)}`;
  }
  return path;
}
