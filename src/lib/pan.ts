// Textos del panorama. 0 = izquierda, 0.5 = centro, 1 = derecha.

/** De 0 (centro) a 100 (a un lado). */
function amount(pan: number): number {
  return Math.round(Math.abs(pan - 0.5) * 200);
}

export function panText(pan: number): string {
  return amount(pan) === 0 ? "C" : String(amount(pan));
}

export function panDescription(pan: number): string {
  if (amount(pan) === 0) return "Centro";
  return `${amount(pan)} a la ${pan < 0.5 ? "izquierda" : "derecha"}`;
}
