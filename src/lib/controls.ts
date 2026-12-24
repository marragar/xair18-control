// Nombre y valor en texto de cada control de una tira (spec 085).

import { STRIP_COLORS } from "./colors";
import { EFFECTS } from "./effects";
import {
  COMP_DETECTORS,
  COMP_ENVELOPES,
  COMP_MODES,
  COMP_RATIOS,
  GATE_MODES,
  KEY_FILTERS,
  keyOptions,
} from "./dynamics";
import { EQ_MODES, EQ_TYPES, GEQ_LABELS } from "./eq";
import { formatDb } from "./fader";
import { panDescription } from "./pan";
import { outputName, sourceGroups } from "./routes";
import { SEND_TAPS } from "./strips";
import type { ControlValue, OutputKind } from "./types";
import { formatValue, type Unit } from "./units";

type Format = Unit | string[] | "switch";

/** Los del gate y el compresor que se llaman igual. */
const DYNAMICS: Record<string, [string, Format]> = {
  attack: ["ataque", "ms"],
  hold: ["hold", "ms"],
  release: ["release", "ms"],
  threshold: ["umbral", "dB"],
  key: ["escucha", keyOptions(() => undefined)],
  "filter.on": ["filtro", "switch"],
  "filter.type": ["tipo de filtro", KEY_FILTERS],
  "filter.freq": ["frecuencia del filtro", "Hz"],
};

const EQ_BAND: Record<string, [string, Format]> = {
  type: ["tipo", EQ_TYPES],
  freq: ["frecuencia", "Hz"],
  gain: ["ganancia", "+dB"],
  q: ["Q", ""],
};

const PARAMS: Record<string, [string, Format]> = {
  "lowcut.on": ["Low-cut", "switch"],
  "lowcut.freq": ["Frecuencia del low-cut", "Hz"],
  "usb.input": ["Entrada", ["Analógica", "USB"]],
  "usb.trim": ["Trim de USB", "+dB"],
  polarity: ["Polaridad", ["Normal", "Invertida"]],
  "gate.on": ["Gate", "switch"],
  "gate.mode": ["Gate: modo", GATE_MODES],
  "gate.range": ["Gate: cuánto baja", "dB"],
  "comp.on": ["Compresor", "switch"],
  "comp.mode": ["Compresor: modo", COMP_MODES],
  "comp.detector": ["Compresor: detector", COMP_DETECTORS],
  "comp.envelope": ["Compresor: forma", COMP_ENVELOPES],
  "comp.ratio": ["Compresor: ratio", COMP_RATIOS.map((ratio) => `${ratio}:1`)],
  "comp.knee": ["Compresor: knee", ""],
  "comp.makeup": ["Compresor: ganancia", "+dB"],
  "comp.auto": ["Compresor: tiempos automáticos", "switch"],
  "comp.mix": ["Compresor: mezcla", "%"],
  "eq.on": ["EQ", "switch"],
  "eq.mode": ["EQ: cuál actúa", EQ_MODES],
  "automix.on": ["Automezcla", "switch"],
  "automix.group": ["Automezcla: grupo", ["Fuera", "X", "Y"]],
  "automix.weight": ["Automezcla: prioridad", "+dB"],
};

function paramInfo(param: string): [string, Format] {
  const known = PARAMS[param];
  if (known) return known;
  const [block, ...rest] = param.split(".");
  if (block === "geq") return [`EQ gráfico, ${GEQ_LABELS[Number(rest[0]) - 1]} Hz`, "+dB"];
  if (block === "eq") {
    const [label, format] = EQ_BAND[rest[1]] ?? [rest[1], ""];
    return [`EQ, banda ${rest[0]}: ${label}`, format];
  }
  const [label, format] = DYNAMICS[rest.join(".")] ?? [param, ""];
  return [`${block === "gate" ? "Gate" : "Compresor"}: ${label}`, format];
}

/** `route.aux` -> `aux`. */
function outputKind(control: string): OutputKind {
  return control.slice("route.".length) as OutputKind;
}

export function controlLabel(control: string, bus: number | null): string {
  if (control.startsWith("route.")) return outputName(outputKind(control), bus ?? 1);
  switch (control) {
    case "sendpan":
      return `Paneo del envío al bus ${bus}`;
    case "fxsend":
      return `Envío a FX ${bus}`;
    case "fxtap":
      return `Punto de envío a FX ${bus}`;
    case "insert":
      return "Efecto insertado";
    case "inserton":
      return "Insert";
    case "link":
      return "Enlace estéreo";
    case "effect":
      return "Efecto cargado";
    case "fxparam":
      return `Parámetro ${bus} del efecto`;
    case "fader":
      return "Fader";
    case "muted":
      return "Mute";
    case "name":
      return "Nombre";
    case "color":
      return "Color";
    case "pan":
      return "Paneo";
    case "gain":
      return "Ganancia";
    case "phantom":
      return "48 V";
    case "send":
      return `Envío al bus ${bus}`;
    case "tap":
      return `Punto de envío al bus ${bus}`;
    default:
      return paramInfo(control)[0];
  }
}

function sourceName(kind: OutputKind, value: number): string {
  const all = sourceGroups(kind, () => "").flatMap((group) =>
    group.options.map((o) => ({ ...o, group: group.title })),
  );
  return all.find((o) => o.value === value)?.label ?? String(value);
}

export function controlText(control: string, value: ControlValue): string {
  if (typeof value === "number") {
    if (control.startsWith("route.")) return sourceName(outputKind(control), value);
    if (control === "effect") return EFFECTS[value]?.name ?? String(value);
    if (control === "insert") {
      return value ? `FX ${Math.ceil(value / 2)} ${value % 2 ? "A" : "B"}` : "ninguno";
    }
    if (control === "fxparam") return `${Math.round(value * 100)} %`;
    if (control === "sendpan") return panDescription(value);
    if (control === "fxtap") return SEND_TAPS[value] ?? String(value);
  }
  if (typeof value === "boolean") return value ? "encendido" : "apagado";
  if (typeof value === "string") return value ? `«${value}»` : "sin nombre";
  // Solo un nivel puede ser -inf.
  if (value === null || ["fader", "send", "fxsend"].includes(control)) {
    return `${formatDb(value)} dB`;
  }
  if (control === "color") return STRIP_COLORS[value]?.label ?? String(value);
  if (control === "pan") return panDescription(value);
  if (control === "gain") return `${formatDb(value)} dB`;
  if (control === "tap") return SEND_TAPS[value] ?? String(value);
  const format = paramInfo(control)[1];
  if (format === "switch") return value ? "encendido" : "apagado";
  return Array.isArray(format) ? (format[value] ?? String(value)) : formatValue(value, format);
}
