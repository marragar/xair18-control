// Spec 084: prueba sin musicos. Pone todas las entradas a escuchar el USB y
// recuerda, en este dispositivo, de donde venia cada una.

import { mixer } from "./mixer.svelte";
import { params } from "./params.svelte";

const KEY = "xair.virtual-check";
const USB = 1;
const ANALOG = 0;

/** Fuente de cada entrada antes de la prueba. */
type Sources = Record<string, number>;

function readAll(): Record<string, Sources> {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return typeof saved === "object" && saved !== null ? (saved as Record<string, Sources>) : {};
  } catch {
    return {};
  }
}

/** Por nombre: la IP cambia de un sitio a otro. */
function mixerKey(): string {
  return mixer.connected?.name || mixer.connected?.ip || "";
}

class VirtualCheckStore {
  busy = $state(false);
  /** Lo anotado de la mesa conectada; null = nada. */
  saved = $state.raw<Sources | null>(null);

  open(): void {
    this.saved = readAll()[mixerKey()] ?? null;
  }

  #remember(sources: Sources | null): void {
    const all = readAll();
    if (sources) all[mixerKey()] = sources;
    else delete all[mixerKey()];
    localStorage.setItem(KEY, JSON.stringify(all));
    this.saved = sources;
  }

  async set(ids: string[], on: boolean): Promise<void> {
    if (this.busy || mixer.locked()) return;
    const now = ids.map((id) => ({ id, source: params.get(id, "usb.input")?.value }));
    // Sin saber lo que hay no se puede volver.
    if (now.some((c) => c.source === undefined)) return;
    const wanted = Object.fromEntries(
      now.map(({ id }) => [id, { "usb.input": on ? USB : (this.saved?.[id] ?? ANALOG) }]),
    );
    this.busy = true;
    try {
      if (on) {
        // Antes de tocar nada. Un canal que ya esta en USB puede ser de una prueba
        // a medias: vale lo que se anoto entonces.
        this.#remember(
          Object.fromEntries(
            now.map(({ id, source }) => [
              id,
              source === ANALOG ? ANALOG : (this.saved?.[id] ?? USB),
            ]),
          ),
        );
      }
      const label = on ? "todos los canales al USB" : "la vuelta a las fuentes de antes";
      const done = await params.applyMany(wanted, label);
      if (!on && done) this.#remember(null);
    } finally {
      this.busy = false;
    }
  }
}

export const virtualCheck = new VirtualCheckStore();
