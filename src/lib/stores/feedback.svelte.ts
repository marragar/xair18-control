// Spec 064: detector de acoples. La mesa analiza una sola senal: aqui se decide
// cual, por turnos si hace falta, y que hacer con lo que se oye.

import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import { formatDb } from "../fader";
import { displayName } from "../strips";
import type { Heard, Howl, MixerInfo } from "../types";
import { formatValue } from "../units";
import { history } from "./history.svelte";
import { meters } from "./meters.svelte";
import { mixer } from "./mixer.svelte";
import { params } from "./params.svelte";
import { settings } from "./settings.svelte";

/** "Por turnos": el principal y los buses. */
const TURNS = ["lr", "bus1", "bus2", "bus3", "bus4", "bus5", "bus6"];
/** Lo que se escucha cada una. */
const DWELL_MS = 3000;
/** Y como mucho, si en ella se oye algo. */
const STICKY_MS = 10_000;
/** Tras cortar sola, se deja ver el efecto antes de repetir. */
const AUTO_EVERY_MS = 2000;
/** Tras un corte que no se ha podido hacer no se insiste enseguida. */
const REFUSED_MS = 30_000;

const REASONS = {
  at_limit: "ya está en el tope de corte",
  no_free_band: "no quedan bandas libres en el ecualizador",
  eq_off: "el ecualizador está quitado y ponerlo cambiaría el sonido",
};

export interface LoggedCut {
  at: string;
  id: string;
  hz: number;
  db: number;
}

export function sourceName(id: string): string {
  return displayName(mixer.strip(id) ?? { id, name: "" });
}

class FeedbackStore {
  on = $state(false);
  /** La senal que tiene el analizador. */
  channel = $state<string | null>(null);
  howls = $state.raw<Howl[]>([]);
  log = $state.raw<LoggedCut[]>([]);
  message = $state("");

  #session: MixerInfo | null = null;
  #since = 0;
  #timer: ReturnType<typeof setInterval> | undefined;
  #unwatch: (() => void) | null = null;
  #listening: Promise<UnlistenFn> | null = null;
  /** Desde cuando se puede volver a cortar sola cada frecuencia de cada senal. */
  #next = new Map<string, number>();
  #cutting = false;

  start(): void {
    if (this.on || !mixer.connected) return;
    this.#listening ??= mixerClient.onFeedback((heard) => this.#heard(heard));
    this.#session = mixer.connected;
    this.#unwatch = meters.watch("rta");
    this.#next.clear();
    this.on = true;
    this.retune();
    this.#timer = setInterval(() => this.#turn(), 500);
  }

  stop(): void {
    if (!this.on) return;
    this.on = false;
    clearInterval(this.#timer);
    this.#unwatch?.();
    this.howls = [];
    this.channel = null;
    if (mixer.connected === this.#session) void this.#listen(null);
  }

  /** Al cambiar lo que se quiere escuchar. */
  retune(): void {
    if (!this.on) return;
    const source = settings.values.feedbackSource;
    void this.#listen(source === "turns" ? TURNS[0] : source);
  }

  /** Si se cambia de mesa o se pierde, se deja de vigilar. */
  session(now: MixerInfo | null): void {
    if (this.on && now !== this.#session) {
      this.stop();
      this.message = "Se ha dejado de vigilar al cambiar la conexión.";
    }
  }

  async #listen(id: string | null): Promise<void> {
    this.channel = id;
    this.howls = [];
    this.#since = Date.now();
    try {
      await mixerClient.listenFeedback(id);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  #turn(): void {
    if (settings.values.feedbackSource !== "turns" || !this.channel) return;
    const heard = Date.now() - this.#since;
    if (heard < DWELL_MS || (this.howls.length > 0 && heard < STICKY_MS)) return;
    void this.#listen(TURNS[(TURNS.indexOf(this.channel) + 1) % TURNS.length]);
  }

  #heard({ id, howls }: Heard): void {
    if (!this.on || id !== this.channel) return;
    this.howls = howls;
    if (settings.values.feedbackMode !== "auto" || this.#cutting) return;
    const due = howls.find((h) => h.urgent && Date.now() >= (this.#next.get(key(id, h.hz)) ?? 0));
    if (due) void this.cut(id, due.hz);
  }

  /** `false` si no habia forma de cortar: el motivo queda en `message`. */
  async cut(id: string, hz: number): Promise<boolean> {
    if (this.#cutting) return true;
    this.#cutting = true;
    const at = key(id, hz);
    this.#next.set(at, Date.now() + AUTO_EVERY_MS);
    try {
      const cut = await mixerClient.cutFeedback(id, hz, settings.values.feedbackMax);
      if (cut.kind === "refused") {
        this.#next.set(at, Date.now() + REFUSED_MS);
        this.message = `${sourceName(id)}, ${formatValue(hz, "Hz")}: ${REASONS[cut.reason]}.`;
        return false;
      }
      const { param, before, after } = cut;
      history.record({
        key: `cut:${id}:${param}`,
        label: `corte en ${formatValue(cut.hz, "Hz")} de ${sourceName(id)}`,
        after,
        current: () => params.get(id, param)?.value ?? after,
        restore: () => void this.#restore(id, param, before),
        tolerance: 0.3,
      });
      const db = after - before;
      const time = new Date().toLocaleTimeString("es", { hour: "2-digit", minute: "2-digit" });
      this.log = [{ at: time, id, hz: cut.hz, db }, ...this.log].slice(0, 20);
      this.message = `${sourceName(id)}: ${formatDb(db)} dB en ${formatValue(cut.hz, "Hz")}.`;
    } catch (e) {
      this.#next.set(at, Date.now() + REFUSED_MS);
      mixer.error = errorMessage(e);
    } finally {
      this.#cutting = false;
    }
    // Un fallo de envio ya se ensena aparte.
    return true;
  }

  async #restore(id: string, param: string, value: number): Promise<void> {
    try {
      await mixerClient.restoreCut(id, param, value);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }
}

/** Por tercios de octava: el mismo acople baila un poco. */
function key(id: string, hz: number): string {
  return `${id}:${Math.round(3 * Math.log2(hz / 20))}`;
}

export const feedback = new FeedbackStore();
