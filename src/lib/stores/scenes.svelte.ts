// Escenas de la mesa (spec 043).

import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import type {
  MixerEvent,
  RecallScope,
  Scene,
  ScopeItemId,
  ScopePresetId,
  ScopeResult,
} from "../types";
import { history } from "./history.svelte";
import { mixer } from "./mixer.svelte";
import { params } from "./params.svelte";

/** Lo que se da a la mesa para aplicar una escena antes de leerla. Sin medir. */
const SETTLE_MS = 300;
/** Las respuestas a nuestras consultas y lo que hacemos llegan tambien como avisos. */
const ECHO_MS = 1000;

type Work = "list" | "load" | "save" | "rename" | "delete" | "scope" | "backup" | "restore";

class ScenesStore {
  /** Avisos para la spec 085: mesa nueva, y mesa igual que una escena. */
  onEnter: () => void = () => {};
  onSettled: (scene: Scene) => void = () => {};
  /** La ultima cargada o guardada. */
  current = $state<Scene | null>(null);
  /** Los 64 huecos; null si aun no se han leido. */
  list = $state<Scene[] | null>(null);
  /** Hueco que se ve en "Escenas". */
  selected = $state(1);
  busy = $state<Work | null>(null);
  /** Que recupera la escena que se mira (spec 045). `value` null: la mesa no lo
   * dice. */
  scope = $state.raw<{ number: number; value: RecallScope | null } | null>(null);
  /** Sube cada vez que la mesa entera cambia: lo leido a medias no vale. */
  rewrites = 0;
  #asked = -ECHO_MS;
  #listening: Promise<UnlistenFn> | null = null;

  /** Al entrar en una mesa. */
  start(): void {
    this.#listening ??= mixerClient.onMixerEvent((e) => void this.#apply(e));
    this.current = null;
    this.list = null;
    this.scope = null;
    // Tambien al volver a la misma mesa: puede haber cambiado entretanto.
    params.reset();
    this.onEnter();
    void this.#readCurrent();
  }

  async #readCurrent(): Promise<void> {
    const session = mixer.connected;
    this.#asked = performance.now();
    // Sin escenas se puede mezclar: si no contesta, no se ensena ninguna.
    const current = await mixerClient.getCurrentSnapshot().catch(() => null);
    if (mixer.connected === session) this.current = current;
  }

  async loadList(): Promise<void> {
    await this.work("list", async () => {
      const list = await mixerClient.getSnapshots();
      this.list = list;
    });
  }

  /** Carga una escena y vuelve a leer la mesa. Devuelve si la mesa la ha
   * cargado. `inConcert`: tambien en modo concierto (spec 081). */
  async load(number: number, inConcert = false): Promise<boolean> {
    let loaded = false;
    await this.work(
      "load",
      async () => {
        await mixerClient.loadSnapshot(number);
        loaded = true;
        await this.#changed(number);
        this.#asked = performance.now();
      },
      inConcert,
    );
    return loaded;
  }

  /** Devuelve si la mesa lo ha confirmado. */
  async save(number: number, name: string): Promise<boolean> {
    let done = false;
    await this.work("save", async () => {
      const saved = await mixerClient.saveSnapshot(number, name);
      done = saved === name;
      // El aviso de este guardado puede llegar despues de acabar.
      this.#asked = performance.now();
      this.#rename(number, saved);
      this.current = { number, name: saved };
      if (saved === name) this.onSettled(this.current);
      if (this.selected === number) void this.readScope(number);
      if (saved !== name) {
        mixer.error = `La mesa no confirma que haya guardado la escena ${number}. Compruébalo.`;
      }
    });
    return done;
  }

  /** Devuelve si la mesa lo ha confirmado. */
  async rename(number: number, name: string): Promise<boolean> {
    let done = false;
    await this.work("rename", async () => {
      const left = await mixerClient.renameSnapshot(number, name);
      done = left === name;
      this.#rename(number, left);
      if (left !== name) mixer.error = `La mesa no confirma el nombre de la escena ${number}.`;
    });
    return done;
  }

  async remove(number: number): Promise<void> {
    await this.work("delete", async () => {
      const left = await mixerClient.deleteSnapshot(number);
      this.#rename(number, left);
      if (left) mixer.error = `La mesa no confirma que haya borrado la escena ${number}.`;
      else if (this.current?.number === number) this.current = null;
    });
  }

  async readScope(number: number): Promise<void> {
    const session = mixer.connected;
    this.scope = null;
    // Sin alcance se puede usar la escena igual.
    const value = await mixerClient.getRecallScope(number).catch(() => null);
    if (mixer.connected === session && this.selected === number) this.scope = { number, value };
  }

  async setScope(number: number, item: ScopeItemId, on: boolean): Promise<void> {
    await this.#editScope(number, () => mixerClient.setRecallScope(number, item, on));
  }

  async presetScope(number: number, preset: ScopePresetId): Promise<void> {
    await this.#editScope(number, () => mixerClient.applyScopePreset(number, preset));
  }

  async #editScope(number: number, edit: () => Promise<ScopeResult>): Promise<void> {
    await this.work("scope", async () => {
      const { confirmed, scope } = await edit();
      if (this.selected === number) this.scope = { number, value: scope };
      if (!confirmed) {
        mixer.error = `La mesa no confirma lo que recupera la escena ${number}. Compruébalo.`;
      }
    });
  }

  /** Una cosa a la vez: lo que lee o cambia la mesa entera no se mezcla. */
  async work(kind: Work, run: () => Promise<void>, inConcert = false): Promise<void> {
    if (this.busy) return;
    // En concierto se puede mirar y guardar en un archivo, no cambiar la mesa.
    if (!inConcert && kind !== "list" && kind !== "backup" && mixer.locked()) return;
    this.busy = kind;
    try {
      await run();
    } catch (e) {
      mixer.error = errorMessage(e);
    } finally {
      this.busy = null;
    }
  }

  /** Vuelve a leer lo que se ve. Lo que se podia deshacer ya no vale. */
  async reread(): Promise<void> {
    this.rewrites += 1;
    params.reset();
    await mixer.refresh();
    history.clear();
  }

  /** La mesa entera ha cambiado: lo leido y lo que se podia deshacer ya no vale. */
  async #changed(number: number): Promise<void> {
    const name = this.list?.find((scene) => scene.number === number)?.name ?? "";
    this.current = { number, name };
    history.clear();
    await new Promise((resolve) => setTimeout(resolve, SETTLE_MS));
    await this.reread();
    if (!name) await this.#readCurrent();
    this.onSettled(this.current ?? { number, name });
  }

  #rename(number: number, name: string): void {
    const scene = this.list?.find((s) => s.number === number);
    if (scene) scene.name = name;
    if (this.current?.number === number) this.current.name = name;
  }

  async #apply(event: MixerEvent): Promise<void> {
    if (event.kind === "scenename") this.#rename(event.number, event.name);
    if (event.kind !== "scene" || this.busy === "load" || this.busy === "save") return;
    const echo = performance.now() - this.#asked < ECHO_MS;
    if (echo && (!this.current || this.current.number === event.number)) return;
    try {
      await this.#changed(event.number);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }
}

export const scenes = new ScenesStore();
