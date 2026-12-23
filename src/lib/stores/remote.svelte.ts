// El movil de un musico (spec 076): presentar la invitacion, leer la escucha y
// volver a intentarlo si se corta.

import { Denied, errorMessage, mixerClient, type Hello } from "../mixer-client";
import type { MixerInfo } from "../types";
import { mixer } from "./mixer.svelte";

type Status = "joining" | "ready" | "offline" | "no-mixer" | "denied" | "no-invite";

const RETRY_MS = 2000;

/** La mesa esta detras del ordenador: no hay mas datos suyos que ensenar. */
const BEHIND: MixerInfo = { ip: "", name: "Mesa", model: "", firmware: "" };

class RemoteStore {
  status = $state<Status>("joining");
  hello = $state<Hello | null>(null);
  message = $state("");

  #token = "";
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Las lecturas van de una en una. */
  #queue: Promise<void> = Promise.resolve();

  start(): void {
    this.#token = new URLSearchParams(location.hash.slice(1)).get("k") ?? "";
    if (!this.#token) {
      this.status = "no-invite";
      return;
    }
    void this.#join();
  }

  async #join(): Promise<void> {
    clearTimeout(this.#timer);
    try {
      this.hello = await mixerClient.join(this.#token, {
        closed: () => this.#lost(),
        reload: () => this.#reload(),
      });
      this.#reload();
    } catch (e) {
      if (e instanceof Denied) {
        this.status = "denied";
        this.message = e.message;
      } else {
        this.#lost();
      }
    }
  }

  #lost(): void {
    this.status = "offline";
    void mixer.disconnect();
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#join(), RETRY_MS);
  }

  #reload(): void {
    this.#queue = this.#queue.then(async () => {
      // La vista se quita: al volver a montarse pide otra vez los envios.
      this.status = "joining";
      await mixer.disconnect();
      await mixer.connect(BEHIND);
      if (mixer.connected) {
        this.status = "ready";
      } else {
        this.status = "no-mixer";
        this.message = errorMessage(mixer.error);
      }
    });
  }
}

export const remote = new RemoteStore();
