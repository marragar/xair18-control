// Seccion visible (spec 067). La sesion con la mesa vive en mixer.svelte.ts.

import type { SectionId } from "../sections";

class NavStore {
  section = $state<SectionId>("mix");
  /** Pantalla de conexion abierta sin haber cortado la sesion (RF-8). */
  showConnection = $state(false);

  go(section: SectionId): void {
    this.section = section;
  }

  openConnection(): void {
    this.showConnection = true;
  }

  closeConnection(): void {
    this.showConnection = false;
  }

  reset(): void {
    this.section = "mix";
    this.showConnection = false;
  }
}

export const nav = new NavStore();
