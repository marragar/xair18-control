// Como se escriben y se leen los valores de los parametros (spec 022).

import { formatDb } from "./fader";

/** "+dB" es para lo que sube o baja: lleva signo. */
export type Unit = "Hz" | "dB" | "+dB" | "ms" | "%" | "";

/** Cifras segun el tamano: 0.25, 12.5, 340. */
function short(value: number): string {
  const digits = Math.abs(value) >= 100 ? 0 : Math.abs(value) >= 10 ? 1 : 2;
  return String(Number(value.toFixed(digits)));
}

export function formatValue(value: number, unit: Unit): string {
  switch (unit) {
    case "dB":
      return `${value.toFixed(1)} dB`;
    case "+dB":
      // Hay pasos de 0,25 dB: con un decimal no se verian enteros.
      return Number.isInteger(value * 4) && !Number.isInteger(value * 2)
        ? `${value > 0 ? "+" : ""}${value.toFixed(2)} dB`
        : `${formatDb(value)} dB`;
    case "Hz":
      return value >= 1000 ? `${short(value / 1000)} kHz` : `${short(value)} Hz`;
    case "ms":
      return value >= 1000 ? `${short(value / 1000)} s` : `${short(value)} ms`;
    case "%":
      return `${Math.round(value)} %`;
    default:
      return short(value);
  }
}

/** Entiende "100", "1,2 k", "1.2 kHz" o "2 s". NaN si no hay un numero. */
export function parseValue(text: string, unit: Unit): number {
  const match = /^\s*([+-]?\d*[.,]?\d+)\s*([a-z%]*)/i.exec(text);
  if (!match) return NaN;
  const value = Number(match[1].replace(",", "."));
  const suffix = match[2].toLowerCase();
  const thousands = (unit === "Hz" && suffix.startsWith("k")) || (unit === "ms" && suffix === "s");
  return thousands ? value * 1000 : value;
}
