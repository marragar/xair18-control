// Deshacer (spec 071): lo ultimo que se ha cambiado desde esta app.

import { settings } from "./settings.svelte";

type Value = number | string | boolean;

export interface Change {
  /** El control, como `fader:ch1`. */
  key: string;
  /** Para los avisos: "fader del canal 1". */
  label: string;
  /** Como queda. */
  after: Value;
  /** Lo que hay ahora; undefined si ya no se sabe. */
  current: () => Value | undefined;
  /** Lo vuelve a dejar como estaba. */
  restore: () => void;
  /** Se mueve de seguido: varios cambios cercanos son uno. */
  continuous?: boolean;
  /** Diferencia que se da por redondeo de la mesa. */
  tolerance?: number;
}

interface Entry {
  /** Los cambios seguidos con el mismo `id` se juntan. */
  id: string;
  label: string;
  at: number;
  changes: Change[];
}

const MAX_ENTRIES = 50;
/** Pausa a partir de la cual es otro cambio. */
const SAME_MOVE_MS = 1500;
/** La mesa redondea lo que se le manda: un fader tiene 1024 posiciones. */
const TOLERANCE = 0.002;
const NOTICE_MS = 4000;
/** Lo que se puede mover en modo concierto (spec 073). */
const LIVE = /^(fader|muted|send|fxsend|groupfader|groupmute):/;

function untouched({ current, after, tolerance = TOLERANCE }: Change): boolean {
  const now = current();
  if (typeof now === "number" && typeof after === "number") {
    return Math.abs(now - after) <= tolerance;
  }
  return now === after;
}

class HistoryStore {
  #entries = $state.raw<Entry[]>([]);
  /** Lo que acaba de pasar al deshacer. */
  notice = $state("");
  #noticeTimer: ReturnType<typeof setTimeout> | undefined;
  #group: { id: string; label: string } | null = null;
  #quiet = false;

  /** Que se deshara; null si no hay nada. */
  get next(): string | null {
    return this.#entries.at(-1)?.label ?? null;
  }

  record(change: Change): void {
    if (this.#quiet) return;
    const id = this.#group?.id ?? change.key;
    const now = performance.now();
    const last = this.#entries.at(-1);
    const joins = this.#group !== null || change.continuous;
    if (last?.id === id && joins && now - last.at < SAME_MOVE_MS) {
      last.at = now;
      const known = last.changes.find((c) => c.key === change.key);
      // Se vuelve al principio del movimiento, no a su ultimo paso.
      if (known) known.after = change.after;
      else last.changes.push(change);
      return;
    }
    const label = this.#group?.label ?? change.label;
    this.#entries = [...this.#entries, { id, label, at: now, changes: [change] }].slice(
      -MAX_ENTRIES,
    );
  }

  /** Lo que se cambie dentro de `run` se deshace de una vez. */
  group(id: string, label: string, run: () => void): void {
    this.#group = { id, label };
    try {
      run();
    } finally {
      this.#group = null;
    }
  }

  /** Lo que se cambie dentro de `run` no se apunta: es repetir algo ya apuntado. */
  quietly(run: () => void): void {
    this.#quiet = true;
    try {
      run();
    } finally {
      this.#quiet = false;
    }
  }

  /** La mesa ha redondeado el ultimo cambio de un control. */
  settle(key: string, after: Value): void {
    const change = this.#last(key)?.changes.find((c) => c.key === key);
    if (change) change.after = after;
  }

  /** La mesa no ha aceptado el ultimo cambio de un control. */
  drop(key: string): void {
    const entry = this.#last(key);
    if (!entry) return;
    entry.changes = entry.changes.filter((c) => c.key !== key);
    if (!entry.changes.length) this.#entries = this.#entries.filter((e) => e !== entry);
  }

  #last(key: string): Entry | undefined {
    return [...this.#entries].reverse().find((e) => e.changes.some((c) => c.key === key));
  }

  undo(): void {
    const entry = this.#entries.at(-1);
    if (!entry) return;
    if (settings.values.concert && !entry.changes.every((c) => LIVE.test(c.key))) {
      this.#say(`Modo concierto: no se deshace ${entry.label}.`);
      return;
    }
    this.#entries = this.#entries.slice(0, -1);
    // Lo que ha movido otro despues no se toca (RF-4).
    const mine = entry.changes.filter(untouched);
    this.quietly(() => mine.forEach((change) => change.restore()));
    const all = mine.length === entry.changes.length;
    this.#say(
      all
        ? `Deshecho: ${entry.label}`
        : `${mine.length ? "Deshecho solo en parte" : "No se deshace"}: ${entry.label}. Lo ha cambiado después otro dispositivo.`,
    );
  }

  clear(): void {
    this.#entries = [];
    this.#say("");
  }

  #say(text: string): void {
    this.notice = text;
    clearTimeout(this.#noticeTimer);
    if (text) this.#noticeTimer = setTimeout(() => (this.notice = ""), NOTICE_MS);
  }
}

export const history = new HistoryStore();
