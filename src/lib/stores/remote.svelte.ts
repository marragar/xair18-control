// El movil de un musico (specs 076 y 077): presentar el codigo, leer la escucha,
// atender a los permisos y volver a intentarlo si se corta.

import { Denied, errorMessage, mixerClient, type Hello } from "../mixer-client";
import type { MixerInfo } from "../types";
import { mixer } from "./mixer.svelte";

type Status = "joining" | "ready" | "paused" | "offline" | "no-mixer" | "denied" | "no-invite";

const RETRY_MS = 2000;

/** La mesa esta detras del ordenador: no hay mas datos suyos que ensenar. */
const BEHIND: MixerInfo = { ip: "", name: "Mesa", model: "", firmware: "" };

/** El codigo propio que se recibio al usar una invitacion. */
function recall(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function keep(key: string, token: string | null): void {
  try {
    if (token === null) localStorage.removeItem(key);
    else localStorage.setItem(key, token);
  } catch {
    // Sin almacenamiento: la proxima vez se entra como movil nuevo.
  }
}

class RemoteStore {
  status = $state<Status>("joining");
  hello = $state<Hello | null>(null);
  message = $state("");

  #invite = "";
  #key = "";
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Las lecturas van de una en una. */
  #queue: Promise<void> = Promise.resolve();

  start(): void {
    this.#invite = new URLSearchParams(location.hash.slice(1)).get("k") ?? "";
    if (!this.#invite) {
      this.status = "no-invite";
      return;
    }
    this.#key = `xair-control.device:${this.#invite}`;
    void this.#join();
  }

  async #join(): Promise<void> {
    clearTimeout(this.#timer);
    const own = recall(this.#key);
    try {
      this.hello = await mixerClient.join(own ?? this.#invite, {
        closed: () => this.#lost(),
        reload: () => this.#reload(),
        changed: (hello) => this.#changed(hello),
        denied: (reason) => this.#denied(reason),
      });
      keep(this.#key, this.hello.token);
      if (this.hello.paused) this.#pause();
      else this.#reload();
    } catch (e) {
      if (!(e instanceof Denied)) {
        this.#lost();
      } else if (own !== null) {
        // El codigo propio ya no vale (le han quitado el acceso o la app ha
        // olvidado a todos): con la invitacion, por si sigue valiendo.
        keep(this.#key, null);
        await this.#join();
      } else {
        this.#denied(e.message);
      }
    }
  }

  #changed(hello: Hello): void {
    const wasPaused = this.hello?.paused ?? false;
    this.hello = hello;
    if (hello.paused) this.#pause();
    else if (wasPaused) this.#reload();
  }

  #pause(): void {
    this.status = "paused";
    void mixer.disconnect();
  }

  #denied(reason: string): void {
    this.status = "denied";
    this.message = reason;
    void mixer.disconnect();
  }

  #lost(): void {
    this.status = "offline";
    void mixer.disconnect();
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#join(), RETRY_MS);
  }

  #reload(): void {
    this.#queue = this.#queue.then(async () => {
      if (this.hello?.paused) return;
      // La vista se quita: al volver a montarse pide otra vez los envios.
      this.status = "joining";
      await mixer.disconnect();
      await mixer.connect(BEHIND);
      // Mientras se leia puede haber llegado una pausa, la retirada o un corte.
      const meanwhile = this.status as Status;
      if (this.hello?.paused || meanwhile === "denied" || meanwhile === "offline") return;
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
