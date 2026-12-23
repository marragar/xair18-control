// Escala de los medidores (spec 020): de -60 a 0 dB, lineal en dB.

const FLOOR_DB = -60;

/** Altura de la barra, 0..1. */
export function meterHeight(db: number): number {
  return Math.min(1, Math.max(0, 1 - db / FLOOR_DB));
}
