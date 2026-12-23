// El servidor de musicos visto desde el ordenador (spec 076).

import { errorMessage, mixerClient } from "../mixer-client";
import type { ServerInfo } from "../types";

class ServerStore {
  info = $state<ServerInfo | null>(null);
  busy = $state(false);
  error = $state<string | null>(null);

  async refresh(): Promise<void> {
    await this.#run(async () => {
      this.info = await mixerClient.serverStatus();
    });
  }

  async toggle(): Promise<void> {
    await this.#run(async () => {
      if (this.info) {
        await mixerClient.serverStop();
        this.info = null;
      } else {
        this.info = await mixerClient.serverStart();
      }
    });
  }

  async #run(action: () => Promise<void>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.error = null;
    try {
      await action();
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.busy = false;
    }
  }
}

export const server = new ServerStore();
