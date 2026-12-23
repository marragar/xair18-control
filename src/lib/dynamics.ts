// Listas y textos comunes del gate y del compresor (specs 023 y 024). El orden
// es el de la mesa: docs/knowledge/protocol/channel-processing.md.

import type { ChannelState } from "./types";
import { displayName, stripLabel } from "./strips";

export const GATE_MODES = ["Gate", "Exp 2:1", "Exp 3:1", "Exp 4:1", "Ducker"];

export const COMP_MODES = ["Compresor", "Expansor"];
export const COMP_DETECTORS = ["Pico", "RMS"];
export const COMP_ENVELOPES = ["Lineal", "Logarítmica"];
export const COMP_RATIOS = [1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 20, 100];

export interface Compressor {
  expander: boolean;
  /** dB. */
  threshold: number;
  ratio: number;
  /** 0..5, como en la mesa. */
  knee: number;
  /** dB. */
  makeup: number;
  /** 0..1: cuanto de la senal comprimida se mezcla con la original. */
  mix: number;
}

/** Anchura del codo por cada punto de `knee`. Orientativa: no esta publicada. */
const KNEE_DB = 4;

/** dB que salen cuando entran `input` dB. Solo para dibujar la curva. */
export function compressorOutput(input: number, c: Compressor): number {
  const over = input - c.threshold;
  // La recta de cada lado del umbral; el expansor actua por debajo.
  const slope = c.expander ? c.ratio - 1 : 1 / c.ratio - 1;
  const width = c.knee * KNEE_DB;
  const inside = Math.abs(over) < width / 2;
  let change = 0;
  if (inside) {
    const into = c.expander ? width / 2 - over : over + width / 2;
    change = ((c.expander ? -slope : slope) * into ** 2) / (2 * width);
  } else if (c.expander ? over < 0 : over > 0) {
    change = slope * over;
  }
  const wet = 10 ** ((input + change + c.makeup) / 20);
  const dry = 10 ** (input / 20);
  return 20 * Math.log10(wet * c.mix + dry * (1 - c.mix));
}

export const KEY_FILTERS = [
  "Corta graves, 6 dB",
  "Corta graves, 12 dB",
  "Corta agudos, 6 dB",
  "Corta agudos, 12 dB",
  "Banda, Q 1",
  "Banda, Q 2",
  "Banda, Q 3",
  "Banda, Q 5",
  "Banda, Q 10",
];

/** Las tiras que puede escuchar un gate o un compresor; la 0 es la propia. */
const KEY_STRIPS = [
  ...Array.from({ length: 16 }, (_, i) => `ch${i + 1}`),
  ...Array.from({ length: 6 }, (_, i) => `bus${i + 1}`),
];

export function keyStrip(own: string, source: number): string {
  return KEY_STRIPS[source - 1] ?? own;
}

export function keyOptions(strip: (id: string) => ChannelState | undefined): string[] {
  const names = KEY_STRIPS.map((id) => {
    const name = displayName(strip(id) ?? { id, name: "" });
    return `${stripLabel(id)} ${name}`;
  });
  return ["Este canal", ...names];
}
