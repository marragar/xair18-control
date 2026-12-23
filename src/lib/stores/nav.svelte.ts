// Seccion visible (spec 067). La sesion con la mesa vive en mixer.svelte.ts.

import type { SectionId } from "../sections";
import type { LayerId } from "../strips";

class NavStore {
  section = $state<SectionId>("mix");
  /** Pantalla de conexion abierta sin haber cortado la sesion (RF-8). */
  showConnection = $state(false);
  /** Tira que se ve en "Canal" (spec 012). */
  selected = $state("ch1");
  /** Capa de tiras que se ve en "Mezcla" (spec 016). */
  layer = $state<LayerId>("inputs");
  /** Por donde iba el desplazamiento de cada capa (spec 019). */
  readonly scroll: Partial<Record<LayerId, number>> = {};

  go(section: SectionId): void {
    this.section = section;
  }

  openChannel(id: string): void {
    this.selected = id;
    this.section = "channel";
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
