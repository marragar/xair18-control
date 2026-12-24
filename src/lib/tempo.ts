// Spec 082: del pulso marcado a toques al tiempo de un delay.

/** Pulsos que dura cada figura, siendo la negra un pulso. */
export const FIGURES = [
  { name: "1/2", beats: 2 },
  { name: "1/4", beats: 1 },
  { name: "1/8 con puntillo", beats: 0.75 },
  { name: "1/8", beats: 0.5 },
];

const MAX_TAPS = 6;
/** Una pausa mas larga empieza la cuenta de nuevo. */
const PAUSE_MS = 2000;
const MIN_BPM = 40;
const MAX_BPM = 240;

/** Anade un toque (`now` en ms) a los anteriores. `bpm` es null con uno solo. */
export function tapTempo(taps: number[], now: number): { taps: number[]; bpm: number | null } {
  const last = taps.at(-1);
  const next = last !== undefined && now - last < PAUSE_MS ? [...taps, now].slice(-MAX_TAPS) : [now];
  if (next.length < 2) return { taps: next, bpm: null };
  const bpm = (60000 * (next.length - 1)) / (now - next[0]);
  return { taps: next, bpm: Math.max(MIN_BPM, Math.min(MAX_BPM, bpm)) };
}

export function figureMs(bpm: number, beats: number): number {
  return (60000 / bpm) * beats;
}
