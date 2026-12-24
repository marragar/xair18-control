// Spec 087: lo que se escribe en la hoja de escenario. Se guarda en este
// dispositivo, por mesa.

import { mixer } from "./mixer.svelte";

const KEY = "xair.stage-sheet";

interface Sheet {
  title: string;
  /** Lo que se conecta a cada entrada, por id de tira. */
  plugged: Record<string, string>;
}

function readAll(): Record<string, Sheet> {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return typeof saved === "object" && saved !== null ? (saved as Record<string, Sheet>) : {};
  } catch {
    return {};
  }
}

/** Por nombre: la IP cambia de un sitio a otro. */
function mixerKey(): string {
  return mixer.connected?.name || mixer.connected?.ip || "";
}

class StageSheetStore {
  title = $state("");
  plugged = $state<Record<string, string>>({});

  open(): void {
    const saved = readAll()[mixerKey()];
    this.title = saved?.title ?? "";
    this.plugged = { ...saved?.plugged };
  }

  setTitle(title: string): void {
    this.title = title;
    this.#save();
  }

  plug(id: string, what: string): void {
    this.plugged[id] = what;
    this.#save();
  }

  #save(): void {
    const all = readAll();
    all[mixerKey()] = { title: this.title, plugged: this.plugged };
    localStorage.setItem(KEY, JSON.stringify(all));
  }
}

export const stageSheet = new StageSheetStore();
