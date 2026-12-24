// Spec 083: el pico de cada entrada en los ultimos segundos.

import { mixerClient } from "../mixer-client";
import type { Meters } from "../types";
import type { Listened } from "../watch";
import { meters } from "./meters.svelte";
import { mixer } from "./mixer.svelte";

/** Lo que se recuerda un pico: una pausa corta no es una averia. */
const WINDOW_S = 10;
/** Tras un arreglo, lo que tardan en dejar de llegar niveles de antes. */
const SETTLE_MS = 500;
const REFRESH_MS = 500;

interface Track {
  /** Desde cuando cuenta lo que llega. */
  from: number;
  /** Pico de cada segundo. */
  seconds: { at: number; peak: number }[];
}

class WatchStore {
  heard = $state.raw<Record<string, Listened>>({});

  #tracks = new Map<string, Track>();

  /** Escucha hasta que se llame a la funcion devuelta. */
  start(): () => void {
    // Lo de la ultima vez ya es viejo.
    this.#tracks.clear();
    this.heard = {};
    const unwatch = meters.watch("strips");
    const listening = mixerClient.onMeters((frame) => this.#receive(frame));
    const timer = setInterval(() => this.#publish(), REFRESH_MS);
    return () => {
      clearInterval(timer);
      unwatch();
      void listening.then((unlisten) => unlisten());
    };
  }

  /** Vuelve a escuchar un canal: lo de antes del arreglo ya no vale. */
  forget(id: string): void {
    this.#tracks.set(id, { from: performance.now() + SETTLE_MS, seconds: [] });
    const { [id]: _, ...rest } = this.heard;
    this.heard = rest;
  }

  #receive({ block, levels }: Meters): void {
    if (block !== "strips") return;
    const now = performance.now();
    const at = Math.floor(now / 1000);
    for (const { id } of mixer.channels) {
      const peak = levels[id]?.[0];
      if (peak === undefined || !id.startsWith("ch")) continue;
      let track = this.#tracks.get(id);
      if (!track) this.#tracks.set(id, (track = { from: now, seconds: [] }));
      if (now < track.from) continue;
      const last = track.seconds.at(-1);
      if (last?.at === at) last.peak = Math.max(last.peak, peak);
      else track.seconds.push({ at, peak });
    }
  }

  #publish(): void {
    const now = performance.now();
    const oldest = Math.floor(now / 1000) - WINDOW_S;
    const heard: Record<string, Listened> = {};
    for (const [id, track] of this.#tracks) {
      track.seconds = track.seconds.filter((s) => s.at > oldest);
      if (!track.seconds.length) continue;
      heard[id] = {
        peak: Math.max(...track.seconds.map((s) => s.peak)),
        full: now - track.from >= WINDOW_S * 1000,
      };
    }
    this.heard = heard;
  }
}

export const watch = new WatchStore();
