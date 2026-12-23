// Como se llama cada tira en pantalla, segun su identificador.

/** Texto corto de la cabecera: "01" o "LR". */
export function stripLabel(id: string): string {
  if (id === "lr") return "LR";
  return id.slice(2).padStart(2, "0");
}

/** Para etiquetas accesibles: "canal 1" o "principal". */
export function stripTitle(id: string): string {
  if (id === "lr") return "principal";
  return `canal ${id.slice(2)}`;
}

/** Nombre que se ve si la mesa no le ha puesto ninguno. */
export function defaultName(id: string): string {
  return id === "lr" ? "Principal" : "";
}
