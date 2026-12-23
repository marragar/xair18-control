// Espejo de los DTOs de src-tauri/src/dto.rs. Si cambias uno, cambia el otro.

export interface MixerInfo {
  ip: string;
  name: string;
  model: string;
  firmware: string;
}

export interface ChannelState {
  /** Identificador de tira: `ch1`..`ch16`, `aux`, `fx1`..`fx4`, `bus1`..`bus6` o `lr`. */
  id: string;
  /** Normalizado 0..1. */
  fader: number;
  /** dB; null = -inf. */
  db: number | null;
  muted: boolean;
  name: string;
  /** Indice de color de la mesa, 0..15. */
  color: number;
  /** 0 = izquierda, 0.5 = centro, 1 = derecha. null = sin paneo. */
  pan: number | null;
  /** null = la tira no tiene solo. */
  solo: boolean | null;
  /** Bus enlazado con su pareja. */
  linked: boolean;
  /** Ganancia de preamp en dB; null si no se puede tocar desde esta tira. */
  gain: number | null;
  phantom: boolean | null;
}

/** Envio de una tira a un bus. */
export interface SendState {
  id: string;
  /** 1..6. */
  bus: number;
  /** Normalizado 0..1. */
  level: number;
  /** dB; null = -inf. */
  db: number | null;
  /** Punto de envio, 0..5 en el orden de la mesa. */
  tap: number;
}

/** Grupo de medidores que la mesa manda junto (spec 030). */
export type MeterBlock = "strips" | "inputs" | "outputs" | "effects" | "dynamics";

export interface Meters {
  block: MeterBlock;
  /** dB por punto (`ch1`, `lr`, `fxsend1`, `monitor`, `in1`, `usb1`...): uno o dos valores. */
  levels: Record<string, number[]>;
}

/** Bloque de parametros de procesado de una tira (spec 022). */
export type ParamBlock = "preamp" | "gate" | "comp" | "eq";

/** Valor de un parametro de procesado. */
export interface Setting {
  /** Por ejemplo `lowcut.freq`. */
  param: string;
  /** En su unidad: dB, Hz, ms, indice de una lista o 0/1. */
  value: number;
  /** Posicion 0..1 en el recorrido del control. */
  position: number;
  min: number;
  max: number;
}

/** Un hueco de escena de la mesa (spec 043). Sin nombre = vacio. */
export interface Scene {
  number: number;
  name: string;
}

/** Las copias de la mesa guardadas en este dispositivo (spec 046). */
export interface Copies {
  folder: string;
  files: { name: string; modified: number }[];
}

/** Lo que conviene saber de una copia antes de ponerla. */
export interface CopySummary {
  strips: number;
  /** Tiras con los 48 V encendidos. */
  phantom: string[];
}

/** Resultado de escribir muchos valores en la mesa. */
export interface Applied {
  changed: number;
  failed: number;
}

/** Niveles en dB (null = -inf); lo demas, en su unidad. */
export type ControlValue = number | boolean | string | null;

/** Un control que no esta como en la referencia (spec 085). */
export interface Difference {
  id: string;
  /** "fader", "muted", "name", "color", "pan", "gain", "phantom", "send", "tap" o un parametro. */
  control: string;
  /** Solo en "send" y "tap". */
  bus: number | null;
  before: ControlValue;
  now: ControlValue;
}

export type MixerEvent =
  | { kind: "scene"; number: number }
  | { kind: "scenename"; number: number; name: string }
  | { kind: "fader"; id: string; fader: number; db: number | null }
  | { kind: "mute"; id: string; muted: boolean }
  | { kind: "name"; id: string; name: string }
  | { kind: "color"; id: string; color: number }
  | { kind: "pan"; id: string; pan: number }
  | { kind: "solo"; id: string; on: boolean }
  | { kind: "link"; id: string; linked: boolean }
  | { kind: "gain"; id: string; gain: number }
  | { kind: "phantom"; id: string; on: boolean }
  | { kind: "send"; id: string; bus: number; level: number; db: number | null }
  | { kind: "tap"; id: string; bus: number; tap: number }
  | ({ kind: "param"; id: string } & Setting);
