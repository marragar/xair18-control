// Spec 083: que se avisa de un canal, a partir de su pico reciente.

/** Desde aqui roza el maximo. */
const CLIP_DB = -3;
/** Por debajo, lo que llega es ruido. */
const SIGNAL_DB = -50;
/** Con el canal en mute, desde aqui es que esta sonando. */
const PLAYING_DB = -40;
/** Un fader mas bajo se toma por cerrado. */
const OPEN_DB = -40;

export type WarningKind = "clip" | "silent" | "muted";

/** Cuanto se baja la ganancia o se corta de una vez. */
export const STEP_DB = 3;

export const WARNINGS = {
  clip: {
    title: "roza el máximo",
    hint: `Baja ${STEP_DB} dB de ganancia`,
    noGain: "No tiene ganancia: baja la señal donde se genera",
  },
  silent: { title: "casi no da señal", hint: "Mira el cable o el micro. El fader está abierto" },
  muted: { title: "suena, pero está en mute", hint: "Puede que se te haya olvidado abrirlo" },
} as const;

export interface Listened {
  /** El pico mas alto de los ultimos segundos. */
  peak: number;
  /** Si ya se ha escuchado lo bastante para decir que no hay senal. */
  full: boolean;
}

/** Como mucho un aviso por canal. */
export function warningFor(
  heard: Listened,
  strip: { muted: boolean; db: number | null },
): WarningKind | null {
  if (strip.muted) return heard.peak > PLAYING_DB ? "muted" : null;
  if (heard.peak >= CLIP_DB) return "clip";
  const open = strip.db !== null && strip.db > OPEN_DB;
  return open && heard.full && heard.peak < SIGNAL_DB ? "silent" : null;
}
