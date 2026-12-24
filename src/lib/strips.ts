// Como se llama cada tira en pantalla y en que capa esta, segun su
// identificador.

import type { ChannelState } from "./types";

export type LayerId = "inputs" | "returns" | "buses" | "mine" | "groups";

export const LAYERS: { id: LayerId; title: string }[] = [
  { id: "inputs", title: "Entradas" },
  { id: "returns", title: "Retornos" },
  { id: "buses", title: "Buses" },
  { id: "mine", title: "Mi capa" },
  { id: "groups", title: "Grupos" },
];

function number(id: string): string {
  return id.replace(/^\D+/, "");
}

/** El aux in esta en dos capas: al final de Entradas y al principio de Retornos. */
const IN_LAYER: Record<Exclude<LayerId, "mine" | "groups">, (id: string) => boolean> = {
  inputs: (id) => id.startsWith("ch") || id === "aux",
  returns: (id) => id === "aux" || id.startsWith("fx"),
  buses: (id) => id.startsWith("bus"),
};

/**
 * Las tiras de una capa, en el orden en que las manda la mesa. `chosen` son las
 * de "Mi capa" o las del grupo abierto. El master va aparte.
 */
export function layerStrips(
  layer: LayerId,
  strips: ChannelState[],
  chosen: string[],
): ChannelState[] {
  const inLayer =
    layer === "mine" || layer === "groups"
      ? (id: string) => chosen.includes(id)
      : IN_LAYER[layer];
  return strips.filter((s) => s.id !== "lr" && inLayer(s.id));
}

/** Texto corto de la cabecera: "01", "Aux", "FX1", "B1" o "LR". */
export function stripLabel(id: string): string {
  if (id === "lr") return "LR";
  if (id === "aux") return "Aux";
  if (id.startsWith("fx")) return `FX${number(id)}`;
  if (id.startsWith("bus")) return `B${number(id)}`;
  return number(id).padStart(2, "0");
}

/** Para etiquetas accesibles: "canal 1", "aux in", "retorno FX 1"... */
export function stripTitle(id: string): string {
  if (id === "lr") return "principal";
  if (id === "aux") return "aux in";
  if (id.startsWith("fx")) return `retorno FX ${number(id)}`;
  return `${id.startsWith("bus") ? "bus" : "canal"} ${number(id)}`;
}

/** Nombre que se ve si la mesa no le ha puesto ninguno. */
export function defaultName(id: string): string {
  if (id === "lr") return "Principal";
  if (id === "aux") return "Aux in";
  if (id.startsWith("fx")) return `FX ${number(id)}`;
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

export type BlockId = "general" | "preamp" | "gate" | "eq" | "comp" | "insert" | "sends";

export const BLOCK_TITLES: Record<BlockId, string> = {
  general: "General",
  preamp: "Previo",
  gate: "Gate",
  eq: "EQ",
  comp: "Comp",
  insert: "Insert",
  sends: "Envíos",
};

/** Los bloques que tiene cada tipo de tira, sin contar "General" (spec 021). */
export function stripBlocks(id: string): BlockId[] {
  if (id.startsWith("ch")) return ["preamp", "gate", "eq", "comp", "insert", "sends"];
  if (id === "aux" || id.startsWith("fx")) return ["eq", "sends"];
  return ["eq", "comp", "insert"];
}

export const BUS_NUMBERS = [1, 2, 3, 4, 5, 6];

/** Entradas, aux in y retornos mandan senal a los buses. */
export function hasSends(id: string): boolean {
  return id.startsWith("ch") || id === "aux" || id.startsWith("fx");
}

export function hasGate(id: string): boolean {
  return stripBlocks(id).includes("gate");
}

export function hasComp(id: string): boolean {
  return stripBlocks(id).includes("comp");
}

/** Buses y principal tienen seis bandas y ecualizador grafico (spec 026). */
export function hasGeq(id: string): boolean {
  return id === "lr" || id.startsWith("bus");
}

/** Los numeros de las bandas del EQ parametrico de la tira. */
export function eqBands(id: string): number[] {
  return hasGeq(id) ? [1, 2, 3, 4, 5, 6] : [1, 2, 3, 4];
}

/** Aux in, retornos y master tienen izquierda y derecha. */
export function isStereo(id: string): boolean {
  return id === "aux" || id === "lr" || id.startsWith("fx");
}

export const FX_NUMBERS = [1, 2, 3, 4];

/** A los efectos solo mandan entradas y aux in (spec 028). */
export function hasFxSends(id: string): boolean {
  return id.startsWith("ch") || id === "aux";
}

/** A donde van los envios que mueven los faders de "Mezcla". */
export type SendTarget = { kind: "bus" | "fx"; n: number };

/** "B2" o "FX1". */
export function targetLabel(target: SendTarget): string {
  return `${target.kind === "bus" ? "B" : "FX"}${target.n}`;
}

/**
 * Los huecos de insert de una tira, sin contar "ninguno" (spec 029): el master
 * usa un procesador entero; canales y buses, uno de sus dos lados.
 */
export function insertSlots(id: string): { slot: number; fx: number; side: "" | "A" | "B" }[] {
  if (id === "lr") return FX_NUMBERS.map((fx) => ({ slot: fx, fx, side: "" }));
  return FX_NUMBERS.flatMap((fx) => [
    { slot: 2 * fx - 1, fx, side: "A" as const },
    { slot: 2 * fx, fx, side: "B" as const },
  ]);
}

/** Puntos de envio, en el orden de la mesa. */
export const SEND_TAPS = ["Entrada", "Pre EQ", "Post EQ", "Pre fader", "Post fader", "Grupo"];

/** Como llamar a una tira en una lista, aunque no tenga nombre. */
export function displayName(strip: Pick<ChannelState, "id" | "name">): string {
  return strip.name || defaultName(strip.id) || `Canal ${number(strip.id)}`;
}
