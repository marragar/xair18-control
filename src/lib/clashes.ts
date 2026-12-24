// Spec 079: donde se pisan los espectros de dos canales.

/** Por debajo no es el instrumento, es ruido de fondo. */
const SIGNAL_DB = -60;
/** Hasta cuanto por debajo de lo mas fuerte de cada uno cuenta como su zona. */
const BODY_DB = 12;
/** Bandas a cada lado con las que se suaviza. */
const SPREAD = 2;

export function hasSignal(levels: number[]): boolean {
  return Math.max(...levels) >= SIGNAL_DB;
}

/**
 * La banda donde los dos estan mas cerca de su propio maximo a la vez, o null
 * si apenas se pisan. Cada uno contra si mismo: la medida es antes del fader y
 * uno flojo tapa igual cuando se sube.
 */
export function clashBand(a: number[], b: number[]): number | null {
  const topA = Math.max(...a);
  const topB = Math.max(...b);
  const shared = a.map((level, i) => Math.min(level - topA, b[i] - topB));
  let best = 0;
  let score = -Infinity;
  shared.forEach((_, i) => {
    const around = shared.slice(Math.max(0, i - SPREAD), i + SPREAD + 1);
    const mean = around.reduce((sum, v) => sum + v, 0) / around.length;
    if (mean > score) [best, score] = [i, mean];
  });
  return score >= -BODY_DB ? best : null;
}
