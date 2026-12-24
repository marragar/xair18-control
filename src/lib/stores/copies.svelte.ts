// Copias de la mesa en archivos de este dispositivo (spec 046), y las que se
// guardan solas (spec 086).

import { errorMessage, mixerClient } from "../mixer-client";
import type { Copies, CopySummary } from "../types";
import { mixer } from "./mixer.svelte";
import { scenes } from "./scenes.svelte";
import { settings } from "./settings.svelte";

/** Lo que se deja a la app para leer lo suyo antes de la primera copia. */
const FIRST_AUTO_MS = 20_000;

interface Opened extends CopySummary {
  name: string;
  content: string;
}

class CopiesStore {
  /** null si aun no se ha mirado la carpeta. */
  list = $state<Copies | null>(null);
  /** Comprobada y pendiente de confirmar. */
  opened = $state.raw<Opened | null>(null);
  /** Lo ultimo que se ha hecho, con lo que haya faltado. */
  result = $state("");
  /** Por que no vale el archivo elegido. */
  problem = $state("");
  /** Por que no se ha podido guardar la ultima automatica. */
  autoProblem = $state("");
  #copying = false;

  /** Guarda una copia cada `minutes`. Devuelve como pararlo. */
  every(minutes: number): () => void {
    const first = setTimeout(() => void this.auto(), FIRST_AUTO_MS);
    const rest = setInterval(() => void this.auto(), minutes * 60_000);
    return () => {
      clearTimeout(first);
      clearInterval(rest);
    };
  }

  /** No bloquea la pantalla: en directo no se puede parar unos segundos. */
  async auto(): Promise<void> {
    // Un movil bloqueado para un musico no guarda la mesa.
    if (this.#copying || scenes.busy !== null || settings.values.lockedBus > 0) return;
    this.#copying = true;
    const session = mixer.connected;
    const rewrites = scenes.rewrites;
    try {
      const content = await mixerClient.readCopy();
      // Mitad de una escena y mitad de otra no sirve de nada.
      const mixed = scenes.busy !== null || scenes.rewrites !== rewrites;
      if (mixed || mixer.connected !== session) return;
      const saved = await mixerClient.saveAutoCopy(content);
      this.autoProblem = "";
      if (saved && this.list) await this.loadList();
    } catch (e) {
      this.autoProblem = `No se ha podido guardar la copia automática: ${errorMessage(e)}`;
    } finally {
      this.#copying = false;
    }
  }

  async loadList(): Promise<void> {
    try {
      this.list = await mixerClient.listCopies();
    } catch (e) {
      this.problem = errorMessage(e);
    }
  }

  exists(name: string): boolean {
    // En Windows y macOS las mayusculas no distinguen archivos.
    const same = (other: string) => other.toLowerCase() === name.toLowerCase();
    return !!this.list?.files.some((file) => same(file.name));
  }

  /** Devuelve si se ha guardado. */
  async save(name: string, overwrite: boolean): Promise<boolean> {
    let saved = false;
    await scenes.work("backup", async () => {
      this.#clear();
      try {
        const missing = await mixerClient.saveCopy(name, overwrite);
        saved = true;
        this.result = `Guardada «${name}».`;
        if (missing) this.result += ` La mesa no ha contestado a ${values(missing)}: no están en la copia.`;
      } catch (e) {
        this.problem = errorMessage(e);
      }
    });
    await this.loadList();
    return saved;
  }

  /** `label`: como se la llama en pantalla. */
  async open(name: string, auto = false, label = name): Promise<void> {
    await this.#check(label, () => mixerClient.openCopy(name, auto));
  }

  async openFile(file: File): Promise<void> {
    await this.#check(file.name, () => file.text());
  }

  close(): void {
    this.opened = null;
  }

  async #check(name: string, read: () => Promise<string>): Promise<void> {
    this.#clear();
    try {
      const content = await read();
      this.opened = { name, content, ...(await mixerClient.checkCopy(content)) };
    } catch (e) {
      this.problem = `«${name}» no se puede usar: ${errorMessage(e)}`;
    }
  }

  /** Pone en la mesa la copia abierta y vuelve a leerla. */
  async apply(): Promise<void> {
    const copy = this.opened;
    if (!copy) return;
    await scenes.work("restore", async () => {
      this.#clear();
      try {
        const { changed, failed } = await mixerClient.applyCopy(copy.content);
        this.result = changed
          ? `Puesta «${copy.name}»: ${values(changed)} ${changed === 1 ? "cambiado" : "cambiados"}.`
          : `La mesa ya estaba como en «${copy.name}».`;
        if (failed) this.result += ` No se han podido poner ${values(failed)}.`;
      } catch (e) {
        this.problem = `La copia se ha quedado a medias: ${errorMessage(e)}`;
      }
      // Tambien si ha fallado: parte puede estar ya en la mesa.
      if (mixer.connected) await scenes.reread();
    });
  }

  #clear(): void {
    this.opened = null;
    this.result = "";
    this.problem = "";
  }
}

function values(count: number): string {
  return count === 1 ? "1 valor" : `${count} valores`;
}

export const copies = new CopiesStore();
