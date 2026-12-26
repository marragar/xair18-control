// Ajustes de la app, guardados en el dispositivo (specs 019 y 070).

import { DEFAULT_SHORTCUTS, type ActionId, type Shortcuts } from "../shortcuts";
import type { Group, Link, Macro } from "../types";

export interface Settings {
  theme: "noche" | "escenario" | "dia";
  /** Color de seleccion. */
  accent: "verde" | "azul" | "naranja";
  stripWidth: "estrecho" | "normal" | "ancho";
  /** Escala de dB junto al fader. */
  dbScale: boolean;
  /** El espectro de la senal en el EQ y junto a los filtros (spec 075). */
  spectrum: boolean;
  /** Cuanto se queda la marca de pico de los medidores (spec 034). */
  peakHold: "no" | "2s" | "siempre";
  /** El fader solo se mueve si se agarra el mando. */
  guardFaders: boolean;
  /** Pasos mas pequenos con las flechas del teclado. */
  fineKeys: boolean;
  doubleTapZero: boolean;
  confirmPhantom: boolean;
  /** Compensar la mezcla al cambiar la ganancia (spec 059). */
  gainAssist: boolean;
  /** Preguntar antes de cargar una escena (spec 043). */
  confirmScene: boolean;
  /** Cada cuantos minutos se guarda sola una copia (spec 086); 0 = nunca. */
  autoCopy: 0 | 1 | 5 | 15;
  /** Atajos de teclado (spec 072). */
  useShortcuts: boolean;
  shortcuts: Shortcuts;
  /** Simbolos elegidos a mano, por `mesa/tira` (spec 103). */
  symbols: Record<string, string>;
  /** Identificadores de las tiras de "Mi capa" (spec 019). */
  myLayer: string[];
  /** Bus en cuya escucha esta bloqueado el dispositivo; 0 = sin bloqueo (spec 048). */
  lockedBus: number;
  /** Quien usa el dispositivo: el de un musico entra directo a su escucha (spec 049). */
  role: "tecnico" | "musico";
  /** Recordar la mesa y el bus. */
  remember: boolean;
  /** IP de la ultima mesa; "" = ninguna. */
  lastMixer: string;
  /** Escucha de este dispositivo, 1..6. */
  myBus: number;
  /** En concierto: solo faders, mutes, solos y envios (spec 073). */
  concert: boolean;
  /** Canales de cada musico, por bus: la posicion 0 es el bus 1 (spec 077). */
  ownChannels: string[][];
  /** Direccion de este equipo que va en el QR (spec 181); "" = la primera. */
  serveAddress: string;
  /** Escuchas enlazadas; las mantiene esta app, no la mesa (spec 060). */
  links: Link[];
  /** Grupos de canales; los mantiene esta app, no la mesa (spec 061). */
  groups: Group[];
  /** Detector de acoples (spec 064): "turns" o la tira que se escucha. */
  feedbackSource: string;
  feedbackMode: "warn" | "propose" | "auto";
  /** Lo mas que puede bajar una banda, en dB. */
  feedbackMax: number;
  /** Macros (spec 063). */
  macros: Macro[];
  /** De que se avisa (spec 102). */
  alertFeedback: boolean;
  alertMusicians: boolean;
  alertJoins: boolean;
  alertLost: boolean;
  alertClip: boolean;
  alertSilent: boolean;
  alertMuted: boolean;
  /** Notificacion del sistema con la app en segundo plano, y vibracion. */
  alertSystem: boolean;
  alertVibrate: boolean;
  /** Efectos marcados en el catalogo, por su numero en la mesa (spec 036). */
  favoriteFx: number[];
}

export const DEFAULT_SETTINGS: Settings = {
  theme: "noche",
  accent: "verde",
  stripWidth: "normal",
  dbScale: true,
  spectrum: true,
  peakHold: "2s",
  guardFaders: true,
  fineKeys: false,
  doubleTapZero: true,
  confirmPhantom: true,
  gainAssist: false,
  confirmScene: true,
  autoCopy: 5,
  useShortcuts: true,
  shortcuts: DEFAULT_SHORTCUTS,
  symbols: {},
  myLayer: [],
  lockedBus: 0,
  role: "tecnico",
  remember: true,
  lastMixer: "",
  myBus: 1,
  concert: false,
  ownChannels: [[], [], [], [], [], []],
  serveAddress: "",
  links: [],
  groups: [],
  macros: [],
  feedbackSource: "turns",
  feedbackMode: "propose",
  feedbackMax: 6,
  favoriteFx: [],
  alertFeedback: true,
  alertMusicians: true,
  alertJoins: true,
  alertLost: true,
  alertClip: true,
  alertSilent: true,
  alertMuted: true,
  alertSystem: true,
  alertVibrate: true,
};

export const CHOICES = {
  theme: [
    ["noche", "Noche"],
    ["escenario", "Escenario"],
    ["dia", "Día"],
  ],
  accent: [
    ["verde", "Verde"],
    ["azul", "Azul"],
    ["naranja", "Naranja"],
  ],
  stripWidth: [
    ["estrecho", "Estrecho"],
    ["normal", "Normal"],
    ["ancho", "Ancho"],
  ],
  feedbackMode: [
    ["warn", "Avisar"],
    ["propose", "Proponer"],
    ["auto", "Automático"],
  ],
  feedbackMax: [
    [3, "3 dB"],
    [6, "6 dB"],
    [9, "9 dB"],
  ],
  peakHold: [
    ["no", "No"],
    ["2s", "2 s"],
    ["siempre", "Siempre"],
  ],
  role: [
    ["tecnico", "Técnico"],
    ["musico", "Músico"],
  ],
  autoCopy: [
    [0, "Nunca"],
    [1, "1 min"],
    [5, "5 min"],
    [15, "15 min"],
  ],
  myBus: [
    [1, "B1"],
    [2, "B2"],
    [3, "B3"],
    [4, "B4"],
    [5, "B5"],
    [6, "B6"],
  ],
} as const;

const KEY = "xair-control.settings";

const LINKABLE = ["fader", "sends", "mute", "solo", "pan", "gate", "comp", "eq"];

const object = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null;

function isStep(value: unknown): boolean {
  if (!object(value) || typeof value.id !== "string") return false;
  const { kind, muted, db, bus } = value;
  const level = db === null || typeof db === "number";
  if (kind === "mute") return typeof muted === "boolean";
  if (kind === "fader") return level;
  if (kind === "fader_by") return typeof db === "number";
  if (kind === "send") return isBus(bus) && level;
  return kind === "send_by" && isBus(bus) && typeof db === "number";
}

function isTrigger(value: unknown): boolean {
  if (value === null) return true;
  if (!object(value)) return false;
  const whens = ["above", "below", "muted", "unmuted"];
  return (
    typeof value.id === "string" &&
    whens.includes(value.when as string) &&
    typeof value.db === "number"
  );
}

function isMacro(value: unknown): boolean {
  return (
    object(value) &&
    Number.isInteger(value.id) &&
    typeof value.name === "string" &&
    Array.isArray(value.steps) &&
    value.steps.every(isStep) &&
    isTrigger(value.trigger)
  );
}

function isGroup(value: unknown): boolean {
  if (typeof value !== "object" || value === null) return false;
  const { id, name, color, symbol, members, linked, level, db } = value as Record<string, unknown>;
  return (
    Number.isInteger(id) &&
    typeof name === "string" &&
    Number.isInteger(color) &&
    typeof symbol === "string" &&
    Array.isArray(members) &&
    members.every((m) => typeof m === "string") &&
    Array.isArray(linked) &&
    linked.every((l) => LINKABLE.includes(l as string)) &&
    typeof level === "number" &&
    level >= 0 &&
    level <= 1 &&
    (db === null || typeof db === "number")
  );
}

const isBus = (v: unknown) => typeof v === "number" && Number.isInteger(v) && v >= 1 && v <= 6;

function isLink(value: unknown): boolean {
  if (typeof value !== "object" || value === null) return false;
  const { bus, from, mode } = value as Record<string, unknown>;
  return isBus(bus) && (from === null || isBus(from)) && (mode === "exact" || mode === "relative");
}

function fits(key: keyof Settings, value: unknown): boolean {
  if (key in CHOICES) {
    return CHOICES[key as keyof typeof CHOICES].some(([choice]) => choice === value);
  }
  if (key === "lastMixer" || key === "feedbackSource" || key === "serveAddress") {
    return typeof value === "string";
  }
  if (key === "symbols") {
    return (
      typeof value === "object" &&
      value !== null &&
      !Array.isArray(value) &&
      Object.values(value).every((symbol) => typeof symbol === "string")
    );
  }
  const ids = (v: unknown) => Array.isArray(v) && v.every((id) => typeof id === "string");
  if (key === "myLayer") return ids(value);
  if (key === "favoriteFx") return Array.isArray(value) && value.every(Number.isInteger);
  if (key === "links") return Array.isArray(value) && value.every(isLink);
  if (key === "groups") return Array.isArray(value) && value.every(isGroup);
  if (key === "macros") return Array.isArray(value) && value.every(isMacro);
  if (key === "ownChannels") return Array.isArray(value) && value.length === 6 && value.every(ids);
  if (key === "lockedBus") {
    return typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 6;
  }
  return typeof value === "boolean";
}

/** Las acciones nuevas toman su tecla de fabrica, si nadie la usa ya. */
function loadShortcuts(saved: unknown): Shortcuts {
  const known = typeof saved === "object" && saved !== null ? (saved as Partial<Shortcuts>) : {};
  const out = { ...DEFAULT_SHORTCUTS };
  const ids = Object.keys(out) as ActionId[];
  const used = Object.values(known);
  for (const id of ids) {
    const key = known[id];
    if (typeof key === "string") out[id] = key;
    else if (used.includes(out[id])) out[id] = "";
  }
  return out;
}

/** Lo guardado puede ser de otra version o estar roto: solo se toma lo que encaja. */
function load(): Settings {
  const out: Settings = structuredClone(DEFAULT_SETTINGS);
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    if (typeof saved !== "object" || saved === null) return out;
    for (const key of Object.keys(out) as (keyof Settings)[]) {
      const value = (saved as Record<string, unknown>)[key];
      if (key === "shortcuts") {
        out.shortcuts = loadShortcuts(value);
        continue;
      }
      if (fits(key, value)) Object.assign(out, { [key]: value });
    }
  } catch {
    // Sin almacenamiento o con datos ilegibles: valores por defecto.
  }
  return out;
}

/** El aspecto se aplica en la raiz del documento; los colores, en app.css. */
function apply(values: Settings): void {
  const root = document.documentElement.dataset;
  root.theme = values.theme;
  root.accent = values.accent;
  root.stripWidth = values.stripWidth;
}

class SettingsStore {
  values = $state<Settings>(load());

  constructor() {
    apply(this.values);
  }

  /** Cuanto mueve un fader cada pulsacion de una flecha, de 0 a 1. */
  get fineStep(): number {
    return this.values.fineKeys ? 0.002 : 0.01;
  }

  set<K extends keyof Settings>(key: K, value: Settings[K]): void {
    this.values[key] = value;
    if (key === "remember" && !value) this.values.lastMixer = "";
    apply(this.values);
    try {
      localStorage.setItem(KEY, JSON.stringify(this.values));
    } catch {
      // Si no se puede guardar, el ajuste vale hasta cerrar la app.
    }
  }
}

export const settings = new SettingsStore();
