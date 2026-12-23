// Como se llama cada tira en pantalla, segun su identificador.

/** Texto corto de la cabecera: "01". */
export function stripLabel(id: string): string {
  return id.slice(2).padStart(2, "0");
}

/** Para etiquetas accesibles: "canal 1". */
export function stripTitle(id: string): string {
  return `canal ${id.slice(2)}`;
}
