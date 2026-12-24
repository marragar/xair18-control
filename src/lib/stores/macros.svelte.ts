// Spec 063: macros. Las guarda este equipo; las que tienen disparador solo
// actuan con la app abierta.

import { errorMessage, mixerClient } from "../mixer-client";
import { formatDb } from "../fader";
import { displayName } from "../strips";
import type { Macro, MacroStep, MacroTrigger } from "../types";
import { history, type Change } from "./history.svelte";
import { mixer } from "./mixer.svelte";
import { settings } from "./settings.svelte";

/** Lo que se tarda como poco en volver a dispararse sola: dos macros que se
 * provocan la una a la otra no deben quedarse en bucle. */
const COOLDOWN_MS = 2000;
/** La mesa redondea lo que se le manda. */
const TOLERANCE_DB = 0.3;
const CLOSED = "closed";

function name(id: string): string {
  return displayName(mixer.strip(id) ?? { id, name: "" });
}

export function stepText(step: MacroStep): string {
  if (step.kind === "mute") return `${step.muted ? "Silenciar" : "Abrir"} ${name(step.id)}`;
  const bus = "bus" in step ? ` en el bus ${step.bus}` : "";
  if (step.kind === "fader" || step.kind === "send") {
    return `${name(step.id)}${bus} a ${formatDb(step.db)} dB`;
  }
  return `${name(step.id)}${bus}: ${step.db < 0 ? "bajar" : "subir"} ${Math.abs(step.db)} dB`;
}

export function triggerText(trigger: MacroTrigger): string {
  const strip = name(trigger.id);
  if (trigger.when === "muted") return `al silenciar ${strip}`;
  if (trigger.when === "unmuted") return `al abrir ${strip}`;
  const way = trigger.when === "above" ? "sube de" : "baja de";
  return `cuando ${strip} ${way} ${formatDb(trigger.db)} dB`;
}

/** undefined si la tira no esta. */
function met(trigger: MacroTrigger): boolean | undefined {
  const strip = mixer.strip(trigger.id);
  if (!strip) return undefined;
  if (trigger.when === "muted") return strip.muted;
  if (trigger.when === "unmuted") return !strip.muted;
  const db = strip.db ?? -Infinity;
  return trigger.when === "above" ? db > trigger.db : db < trigger.db;
}

/** El control que toca un paso y como queda, para poder deshacerlo. */
function change(before: MacroStep, after: MacroStep, back: () => void): Change {
  const label = stepText(after);
  if (after.kind === "mute") {
    return {
      key: `muted:${after.id}`,
      label,
      after: after.muted,
      current: () => mixer.strip(after.id)?.muted,
      restore: back,
    };
  }
  const value = "db" in after ? (after.db ?? CLOSED) : CLOSED;
  const send = after.kind === "send";
  return {
    key: send ? `send:${after.id}:${after.bus}` : `fader:${after.id}`,
    label,
    after: value,
    current: () => {
      if (!send) return mixer.strip(after.id)?.db ?? CLOSED;
      // Un envio que no se ha leido no se puede comprobar.
      const read = mixer.send(after.id, after.bus);
      return read ? (read.db ?? CLOSED) : value;
    },
    restore: back,
    tolerance: TOLERANCE_DB,
  };
}

class MacrosStore {
  /** Lo ultimo que ha pasado, para decirlo en pantalla. */
  notice = $state("");
  #runs = 0;
  /** Como estaba cada disparador la ultima vez que se miro. */
  #was = new Map<number, boolean | undefined>();
  #fired = new Map<number, number>();
  #session = "";

  get all(): Macro[] {
    return settings.values.macros;
  }

  get(id: number | null): Macro | undefined {
    return this.all.find((macro) => macro.id === id);
  }

  add(): number {
    const id = Math.max(0, ...this.all.map((macro) => macro.id)) + 1;
    settings.set("macros", [...this.all, { id, name: `Macro ${id}`, steps: [], trigger: null }]);
    return id;
  }

  update(id: number, patch: Partial<Omit<Macro, "id">>): void {
    // Un disparador nuevo no salta por como estan ya las cosas.
    if (patch.trigger !== undefined) this.#was.delete(id);
    settings.set(
      "macros",
      this.all.map((macro) => (macro.id === id ? { ...macro, ...patch } : macro)),
    );
  }

  remove(id: number): void {
    this.#was.delete(id);
    settings.set(
      "macros",
      this.all.filter((macro) => macro.id !== id),
    );
  }

  async run(id: number): Promise<void> {
    const macro = this.get(id);
    if (!macro?.steps.length) return;
    this.notice = "";
    try {
      const ran = await mixerClient.runSteps($state.snapshot(macro.steps));
      history.group(`macro:${++this.#runs}`, `macro ${macro.name}`, () => {
        for (const { before, after } of ran.done) {
          history.record(change(before, after, () => void this.#back(before)));
        }
      });
      if (ran.failed) mixer.error = `La macro «${macro.name}» se ha quedado a medias: ${ran.failed}`;
      else this.notice = `Macro «${macro.name}» aplicada.`;
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  async #back(step: MacroStep): Promise<void> {
    try {
      const ran = await mixerClient.runSteps([step]);
      if (ran.failed) mixer.error = ran.failed;
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  /**
   * Dispara las que acaban de cumplir su condicion. Se llama desde un efecto:
   * lee los faders y mutes que usan los disparadores.
   */
  watch(): void {
    const session = `${mixer.connected?.ip ?? ""}:${mixer.generation}`;
    if (session !== this.#session) {
      this.#session = session;
      this.#was.clear();
    }
    for (const { id, trigger } of this.all) {
      if (!trigger) continue;
      const now = met(trigger);
      const before = this.#was.get(id);
      this.#was.set(id, now);
      if (before !== false || now !== true) continue;
      if (Date.now() - (this.#fired.get(id) ?? 0) < COOLDOWN_MS) continue;
      this.#fired.set(id, Date.now());
      // Fuera del efecto: ejecutar lee y escribe estado.
      queueMicrotask(() => void this.run(id));
    }
  }
}

export const macros = new MacrosStore();
