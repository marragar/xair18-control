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
  /** Entrada o bus enlazado con su pareja. */
  linked: boolean;
  /** Ganancia de preamp en dB; null si no se puede tocar desde esta tira. */
  gain: number | null;
  phantom: boolean | null;
}

/** Envio de una tira a un bus. */
/** Un paso de una macro (spec 063). Los niveles van en dB; null es cerrado. */
export type MacroStep =
  | { kind: "mute"; id: string; muted: boolean }
  | { kind: "fader"; id: string; db: number | null }
  | { kind: "fader_by"; id: string; db: number }
  | { kind: "send"; id: string; bus: number; db: number | null }
  | { kind: "send_by"; id: string; bus: number; db: number };

/** Cuando se dispara sola una macro. */
export interface MacroTrigger {
  id: string;
  when: "above" | "below" | "muted" | "unmuted";
  /** Umbral del fader, para "above" y "below". */
  db: number;
}

export interface Macro {
  id: number;
  name: string;
  steps: MacroStep[];
  trigger: MacroTrigger | null;
}

/** Lo que ha cambiado una macro. */
export interface Ran {
  done: { before: MacroStep; after: MacroStep }[];
  failed: string | null;
}

/** Un acople que se oye (spec 064). */
export interface Howl {
  hz: number;
  db: number;
  growing: boolean;
  /** Si hay que actuar ya. */
  urgent: boolean;
}

export interface Heard {
  id: string;
  howls: Howl[];
}

export type CutResult =
  | { kind: "done"; id: string; param: string; hz: number; before: number; after: number }
  | { kind: "refused"; reason: "at_limit" | "no_free_band" | "eq_off" };

/** El ecualizador del principal (spec 065). */
export interface MasterEq {
  on: boolean;
  mode: number;
  /** Las 31 bandas del grafico, en dB. */
  gains: number[];
}

/** Lo que se propone tras medir, una entrada por banda. */
export interface RoomProposal {
  hz: number[];
  gains: number[];
  /** Lo medido respecto a la curva; null donde no se oye el ruido. */
  response: (number | null)[];
}

/** Que comparten los canales de un grupo (spec 061). */
export type LinkedParam = "fader" | "sends" | "mute" | "solo" | "pan" | "gate" | "comp" | "eq";

/** Un grupo de canales. Lo guarda este equipo; la mesa no sabe de ellos. */
export interface Group {
  id: number;
  name: string;
  /** Como el de las tiras, 0..15. */
  color: number;
  /** Simbolo de `SYMBOLS`; "" = ninguno. */
  symbol: string;
  members: string[];
  linked: LinkedParam[];
  /** Por donde va su propio fader, 0..1, y en dB (null = cerrado). */
  level: number;
  db: number | null;
}

/** La ganancia enviada (spec 059). */
export interface SentGain {
  db: number;
  /** GainAssist no ha podido compensarlo todo. */
  short: boolean;
}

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
export type MeterBlock = "strips" | "inputs" | "outputs" | "effects" | "dynamics" | "rta";

export interface Meters {
  block: MeterBlock;
  /** dB por punto (`ch1`, `lr`, `fxsend1`, `monitor`, `in1`, `usb1`...): uno o dos valores. */
  levels: Record<string, number[]>;
}

/** Bloque de parametros de procesado de una tira (spec 022). */
export type ParamBlock = "preamp" | "gate" | "comp" | "eq" | "geq" | "automix";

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

/** Una linea del registro de cambios (spec 086). */
export interface JournalRecord {
  /** Milisegundos desde 1970. */
  at: number;
  author: "app" | "phone" | "other";
  /** La escucha del movil. */
  phone?: number;
  what: string;
  id?: string;
  /** Segun `what`: bus, efecto, escena o cuantas tiras. */
  number?: number;
}

/** Un hueco de escena de la mesa (spec 043). Sin nombre = vacio. */
export interface Scene {
  number: number;
  name: string;
}

/** Que recupera una escena al cargarla (spec 045). */
export type ScopeItemId =
  | "faders"
  | "mutes"
  | "sends"
  | "eq"
  | "dynamics"
  | "effects"
  | "routing"
  | "preamp"
  | "config"
  | "monitors";

export type ScopePresetId = "all" | "keepmonitors" | "levels";

export interface RecallScope {
  items: { id: ScopeItemId; state: "on" | "partial" | "off" }[];
  /** Hay algo fuera que ningun interruptor ensena. */
  hidden: boolean;
}

export interface ScopeResult {
  /** La mesa ha quedado como se le ha pedido. */
  confirmed: boolean;
  scope: RecallScope | null;
}

/** Las copias de la mesa guardadas en este dispositivo (spec 046). */
export interface Copies {
  folder: string;
  files: { name: string; modified: number }[];
  /** Las automaticas (spec 086). */
  auto: { name: string; modified: number }[];
}

/** Lo que conviene saber de una copia antes de ponerla. */
export interface CopySummary {
  strips: number;
  /** Si lleva efectos y si lleva routing; las copias antiguas, no (spec 164). */
  effects: boolean;
  routes: boolean;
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

/** Envio de una tira a un efecto (spec 028). */
export interface FxSendState {
  id: string;
  /** 1..4. */
  fx: number;
  level: number;
  db: number | null;
  tap: number;
}

/** Lo que tiene cargado un procesador (spec 036). */
export interface EffectState {
  /** 1..4. */
  fx: number;
  /** Algoritmo, 0..60. */
  effect: number;
}

/** El servidor de musicos en marcha (spec 076). */
export interface ServerInfo {
  port: number;
  /** IPs de este equipo, la mas probable primero. */
  addresses: string[];
  invites: { bus: number; token: string }[];
  devices: Device[];
  notices: Notice[];
}

/** La escucha `bus` sigue a `from`; `null` = mezcla principal (spec 060). */
export interface Link {
  bus: number;
  from: number | null;
  mode: "exact" | "relative";
}

/** Lo que un musico puede avisar (spec 101). */
export type Problem = "cant_hear" | "feedback" | "too_loud" | "help";

/** Aviso de un musico sin atender. */
export interface Notice {
  id: number;
  bus: number;
  kind: Problem;
  /** Milisegundos desde 1970. */
  at: number;
}

/** Lo que ha cambiado un "Mas de mi" (spec 100). */
export interface Nudge {
  sends: { id: string; level: number; db: number | null }[];
  /** Se pedia mas y nada de lo suyo ha podido subir. */
  atCeiling: boolean;
}

/** Movil de un musico (spec 077). */
export interface Device {
  id: number;
  bus: number;
  kind: "phone" | "tablet" | "computer";
  connected: boolean;
  paused: boolean;
  master: boolean;
  /** Tope de sus envios en dB; null = sin tope. */
  ceiling: number | null;
  /** Cuando entro, si es nuevo desde que se sirve (spec 157). */
  joined: number | null;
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
  | ({ kind: "route" } & Route)
  | { kind: "link"; id: string; linked: boolean }
  | { kind: "gain"; id: string; gain: number }
  | { kind: "phantom"; id: string; on: boolean }
  | { kind: "send"; id: string; bus: number; level: number; db: number | null }
  | { kind: "tap"; id: string; bus: number; tap: number }
  | ({ kind: "param"; id: string } & Setting)
  | { kind: "fxsend"; id: string; fx: number; level: number; db: number | null }
  | { kind: "fxtap"; id: string; fx: number; tap: number }
  | { kind: "fxtype"; fx: number; effect: number }
  | { kind: "fxparam"; fx: number; param: number; value: ParamValue }
  | { kind: "insertslot"; id: string; slot: number }
  | { kind: "inserton"; id: string; on: boolean };

/** El efecto insertado en una tira (spec 029). */
export interface InsertState {
  id: string;
  /** 0 ninguno; 1..8 = FX1 A..FX4 B, o 1..4 = FX 1..4 en el master. */
  slot: number;
  on: boolean;
}

/** Valor de un parametro de efecto: un mando (0..1) o la opcion de una lista. */
export interface ParamValue {
  type: "level" | "choice";
  value: number;
}

export interface FxParamState {
  /** 1..64. */
  param: number;
  value: ParamValue;
}

/** Spec 132. `enabled` = esta copia busca actualizaciones. */
export interface UpdateStatus {
  current: string;
  enabled: boolean;
  available: string | null;
}

/** Tipo de salida a la que se le elige que sale por ella (specs 055 a 057). */
export type OutputKind = "aux" | "main" | "p16" | "usb";

/** `source` es el indice en la lista de ese tipo de salida. */
export interface Route {
  output: OutputKind;
  number: number;
  source: number;
}

/** Spec 066: donde esta un canal entre las cuatro cajas. */
export interface Surround {
  /** Izquierda / derecha, 0..1. */
  x: number;
  /** Cuanto esta delante, 0..1; null si no manda nada a esos buses. */
  front: number | null;
  levelDb: number | null;
  frontLinked: boolean;
  rearLinked: boolean;
}

export interface BusLevel {
  bus: number;
  level: number;
  db: number | null;
}

/** Spec 078. */
export interface GainReading {
  id: string;
  /** dB del pico medido con `gain`. */
  peak: number;
  gain: number;
}

export interface GainAdvice {
  id: string;
  kind: "silent" | "fine" | "change" | "limit";
  delta: number;
}
