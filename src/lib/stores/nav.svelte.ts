// Seccion visible (spec 067). La sesion con la mesa vive en mixer.svelte.ts.

import type { SectionId } from "../sections";
import type { BlockId, LayerId, SendTarget } from "../strips";

export type ToolId = "copy" | "gainassist" | "gains" | "clashes" | "surround" | "automix" | "watch" | "virtual" | "macros" | "feedback" | "autoeq" | "concert" | "tempo" | "differences" | "copies" | "sheet";
export type RouteTab = "inputs" | "outputs" | "p16" | "usb" | "links";

class NavStore {
  section = $state<SectionId>("mix");
  /** Pantalla de conexion abierta sin haber cortado la sesion (RF-8). */
  showConnection = $state(false);
  /** Tira que se ve en "Canal" (spec 012). */
  selected = $state("ch1");
  /** Si en "Mezcla" se marca la tira elegida: desde que se usa el teclado (spec 072). */
  marked = $state(false);
  /** Bloque abierto en "Canal" (spec 021). Se mantiene al cambiar de tira. */
  block = $state<BlockId>("general");
  /** Capa de tiras que se ve en "Mezcla" (spec 016). */
  layer = $state<LayerId>("inputs");
  /** Grupo abierto en la capa "Grupos" (spec 061); null = la lista. */
  group = $state<number | null>(null);
  /** A donde van los envios que mueven los faders de "Mezcla"; null = el fader principal. */
  sendTo = $state<SendTarget | null>(null);
  /** Bus que se ve en "Escuchas" (spec 047). */
  monitorBus = $state(1);
  /** Herramienta que se ve en "Herramientas". */
  tool = $state<ToolId>("concert");
  /** Apartado de "Routing". */
  route = $state<RouteTab>("inputs");
  /** Procesador que se ve en "Efectos" (spec 036). */
  processor = $state(1);
  /** Pulso y figura de "Tempo para el delay" (spec 082). */
  bpm = $state(118);
  figure = $state("1/4");
  /** Por donde iba el desplazamiento de cada capa (spec 019). */
  readonly scroll: Partial<Record<LayerId, number>> = {};

  go(section: SectionId): void {
    this.section = section;
  }

  mark(id: string): void {
    this.selected = id;
    this.marked = true;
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
    this.block = "general";
    this.sendTo = null;
    this.showConnection = false;
  }
}

export const nav = new NavStore();
