// Como se llama cada tira en pantalla y en que capa esta, segun su
// identificador.

import type { ChannelState } from "./types";

export type LayerId = "inputs" | "buses";

export const LAYERS: { id: LayerId; title: string }[] = [
  { id: "inputs", title: "Entradas" },
  { id: "buses", title: "Buses" },
];

function number(id: string): string {
  return id.replace(/^\D+/, "");
}

/** Las tiras de una capa. El master va aparte. */
export function layerStrips(layer: LayerId, strips: ChannelState[]): ChannelState[] {
  const prefix = layer === "inputs" ? "ch" : "bus";
  return strips.filter((s) => s.id.startsWith(prefix));
}

/** Texto corto de la cabecera: "01", "B1" o "LR". */
export function stripLabel(id: string): string {
  if (id === "lr") return "LR";
  if (id.startsWith("bus")) return `B${number(id)}`;
  return number(id).padStart(2, "0");
}

/** Para etiquetas accesibles: "canal 1", "bus 1" o "principal". */
export function stripTitle(id: string): string {
  if (id === "lr") return "principal";
  return `${id.startsWith("bus") ? "bus" : "canal"} ${number(id)}`;
}

/** Nombre que se ve si la mesa no le ha puesto ninguno. */
export function defaultName(id: string): string {
  if (id === "lr") return "Principal";
  return id.startsWith("bus") ? `Bus ${number(id)}` : "";
}

/** El paneo de un bus solo tiene sentido si esta enlazado (spec 016). */
export function showsPan(strip: ChannelState): boolean {
  return strip.pan !== null && (!strip.id.startsWith("bus") || strip.linked);
}

/** "1-2" para los buses 1 y 2. */
export function linkedPair(id: string): string {
  const n = Number(number(id));
  const odd = n % 2 === 1 ? n : n - 1;
  return `${odd}-${odd + 1}`;
}
