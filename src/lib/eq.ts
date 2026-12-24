// Curva del EQ (spec 025). Orientativa: filtros analogicos de segundo orden.

/** En el orden de la mesa. */
export const EQ_TYPES = [
  "Corte de graves",
  "Shelf de graves",
  "Campana",
  "Campana vintage",
  "Shelf de agudos",
  "Corte de agudos",
];

/** Que ecualizador actua en un bus o en el principal (spec 026). */
export const EQ_MODES = ["Paramétrico", "Gráfico", "True EQ"];

/** Las 31 bandas del grafico, en Hz. */
export const GEQ_LABELS = [
  "20", "25", "31", "40", "50", "63", "80", "100", "125", "160", "200", "250", "315", "400",
  "500", "630", "800", "1k", "1k2", "1k6", "2k", "2k5", "3k1", "4k", "5k", "6k3", "8k", "10k",
  "12k", "16k", "20k",
];

const LOW_CUT = 0;
const LOW_SHELF = 1;
const HIGH_SHELF = 4;
const HIGH_CUT = 5;
/** Sin pico: la respuesta mas plana. */
const FLAT_Q = Math.SQRT1_2;

export interface EqBand {
  type: number;
  /** Hz. */
  freq: number;
  /** dB. */
  gain: number;
  q: number;
}

export function isCut(type: number): boolean {
  return type === LOW_CUT || type === HIGH_CUT;
}

/** Shelves y cortes tienen una pendiente fija. */
export function usesQ(type: number): boolean {
  return !isCut(type) && type !== LOW_SHELF && type !== HIGH_SHELF;
}

/** Modulo al cuadrado de `a s² + b s + c` en s = jw. */
function power(a: number, b: number, c: number, w: number): number {
  return (c - a * w * w) ** 2 + (b * w) ** 2;
}

function bandDb({ type, freq, gain, q }: EqBand, hz: number): number {
  // Los de agudos son los de graves vistos en un espejo.
  const w = type === HIGH_SHELF || type === HIGH_CUT ? freq / hz : hz / freq;
  const a = 10 ** (gain / 40);
  let ratio: number;
  if (isCut(type)) {
    ratio = w ** 4 / power(1, 1 / FLAT_Q, 1, w);
  } else if (usesQ(type)) {
    ratio = power(1, a / q, 1, w) / power(1, 1 / (a * q), 1, w);
  } else {
    const slope = Math.sqrt(a) / FLAT_Q;
    ratio = (a * a * power(1, slope, a, w)) / power(a, slope, 1, w);
  }
  return 10 * Math.log10(ratio);
}

export function eqDb(bands: EqBand[], hz: number): number {
  return bands.reduce((sum, band) => sum + bandDb(band, hz), 0);
}
