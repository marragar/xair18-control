// Entrar en una mesa (spec 049): lo que hay que hacer ademas de conectar.

import { errorMessage } from "../mixer-client";
import type { MixerInfo } from "../types";
import { discovery } from "./discovery.svelte";
import { mixer } from "./mixer.svelte";
import { nav } from "./nav.svelte";
import { settings } from "./settings.svelte";

export async function connectTo(info: MixerInfo): Promise<void> {
  await mixer.connect(info);
  if (!mixer.connected) return;
  nav.reset();
  const { remember, role, myBus } = settings.values;
  if (remember) settings.set("lastMixer", info.ip);
  nav.monitorBus = myBus;
  if (role === "musico") settings.set("lockedBus", myBus);
}

class LastMixer {
  /** Intentando entrar en la mesa de la ultima vez. */
  trying = $state(false);
}

export const lastMixer = new LastMixer();

/** Al abrir la app. Si la mesa no responde, se queda la pantalla de conexion. */
export async function reconnectLast(): Promise<void> {
  const ip = settings.values.lastMixer;
  if (!settings.values.remember || !ip) return;
  lastMixer.trying = true;
  try {
    const found = await discovery.find(ip);
    // Si mientras tanto se ha elegido otra a mano, manda esa.
    if (found && !mixer.connected && !mixer.connecting) await connectTo(found);
  } catch (e) {
    mixer.error = errorMessage(e);
  } finally {
    lastMixer.trying = false;
  }
}
