// Estado de la busqueda de mezcladores (spec 001).

import { errorMessage, mixerClient } from "../mixer-client";
import type { MixerInfo } from "../types";

type Status = "idle" | "searching" | "done" | "error";

class DiscoveryStore {
  status = $state<Status>("idle");
  mixers = $state<MixerInfo[]>([]);
  error = $state<string | null>(null);
  /** Preguntando a una IP escrita a mano (spec 052). */
  probing = $state(false);

  /** RF-7: no se lanza otra busqueda mientras hay una en curso. */
  async search(timeoutMs = 2000): Promise<void> {
    if (this.status === "searching") return;
    this.status = "searching";
    this.error = null;
    try {
      this.mixers = await mixerClient.discoverMixers(timeoutMs);
      this.status = "done";
    } catch (e) {
      this.error = errorMessage(e);
      this.status = "error";
    }
  }

  /** La mesa que responde en `ip`, o null. Los errores los trata quien llama. */
  async find(ip: string, timeoutMs = 2000): Promise<MixerInfo | null> {
    this.probing = true;
    try {
      return await mixerClient.findMixer(ip, timeoutMs);
    } finally {
      this.probing = false;
    }
  }
}

export const discovery = new DiscoveryStore();
