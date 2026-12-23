// Listas y textos comunes del gate y del compresor (specs 023 y 024). El orden
// es el de la mesa: docs/knowledge/protocol/channel-processing.md.

import type { ChannelState } from "./types";
import { displayName, stripLabel } from "./strips";

export const GATE_MODES = ["Gate", "Exp 2:1", "Exp 3:1", "Exp 4:1", "Ducker"];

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
