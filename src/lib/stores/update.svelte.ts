// Spec 132: si hay una version nueva publicada, y como instalarla.

import { errorMessage, mixerClient } from "../mixer-client";
import type { UpdateStatus } from "../types";

class UpdateStore {
  status = $state<UpdateStatus | null>(null);
  busy = $state<"checking" | "installing" | null>(null);
  /** Solo de lo que ha pedido la persona: al abrir no se molesta. */
  error = $state<string | null>(null);
  /** El aviso se ha apartado hasta que se vuelva a abrir la app. */
  dismissed = $state(false);

  /** `quiet`: al abrir, sin internet no se dice nada. */
  async check(quiet = false): Promise<void> {
    if (this.busy) return;
    this.busy = "checking";
    this.error = null;
    try {
      this.status = await mixerClient.checkUpdate();
    } catch (e) {
      if (!quiet) this.error = errorMessage(e);
    } finally {
      this.busy = null;
    }
  }

  async install(): Promise<void> {
    if (this.busy) return;
    this.busy = "installing";
    this.error = null;
    try {
      // Si va bien, la app se cierra y esto no llega a volver.
      await mixerClient.installUpdate();
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.busy = null;
    }
  }
}

export const update = new UpdateStore();
