// El servidor de musicos visto desde el ordenador (specs 076 y 077).

import { errorMessage, mixerClient } from "../mixer-client";
import type { Device, ServerInfo } from "../types";
import { settings } from "./settings.svelte";

class ServerStore {
  info = $state<ServerInfo | null>(null);
  busy = $state(false);
  error = $state<string | null>(null);

  /** Se entera de los avisos en cualquier pantalla (spec 101). */
  async watch(): Promise<void> {
    await mixerClient.onMusiciansChanged(() => void this.refresh());
    await this.refresh();
  }

  seen(id: number): void {
    void this.#change(() => mixerClient.noticeSeen(id));
  }

  /** Lee como esta. Se llama cada poco para ver quien entra y sale. */
  async refresh(): Promise<void> {
    if (this.busy) return;
    try {
      const info = await mixerClient.serverStatus();
      // Si entretanto se ha encendido o apagado, manda eso.
      if (!this.busy) this.info = info;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  async toggle(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.error = null;
    try {
      if (this.info) {
        await mixerClient.serverStop();
        this.info = null;
      } else {
        // La app no guarda quien es cada canal: se lo recuerda este equipo.
        for (const [index, ids] of settings.values.ownChannels.entries()) {
          await mixerClient.musicianOwn(index + 1, ids);
        }
        this.info = await mixerClient.serverStart();
      }
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.busy = false;
    }
  }

  toggleOwn(bus: number, id: string): void {
    const all = settings.values.ownChannels.map((ids) => [...ids]);
    const ids = all[bus - 1] ?? [];
    all[bus - 1] = ids.includes(id) ? ids.filter((other) => other !== id) : [...ids, id];
    settings.set("ownChannels", all);
    void this.#change(() => mixerClient.musicianOwn(bus, all[bus - 1] ?? []));
  }

  setRules(device: Device, master: boolean, ceiling: number | null): void {
    // Se pinta ya, para que dos toques seguidos no se pisen.
    const own = this.info?.devices.find((d) => d.id === device.id);
    if (own) Object.assign(own, { master, ceiling });
    void this.#change(() => mixerClient.musicianRules(device.id, master, ceiling));
  }

  setPaused(device: Device, paused: boolean): void {
    void this.#change(() => mixerClient.musicianPause(device.id, paused));
  }

  remove(device: Device): void {
    void this.#change(() => mixerClient.musicianRemove(device.id));
  }

  forgetAll(): void {
    void this.#change(() => mixerClient.musicianForgetAll());
  }

  async #change(action: () => Promise<void>): Promise<void> {
    this.error = null;
    try {
      await action();
    } catch (e) {
      this.error = errorMessage(e);
    }
    await this.refresh();
  }
}

export const server = new ServerStore();
