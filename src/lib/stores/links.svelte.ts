// Spec 060: copiar, reiniciar y enlazar escuchas. La mesa no sabe de enlaces:
// los guarda este equipo y los mantiene la app mientras esta abierta.

import { errorMessage, mixerClient } from "../mixer-client";
import type { Link } from "../types";
import { mixer } from "./mixer.svelte";
import { settings } from "./settings.svelte";

export function busName(bus: number): string {
  const name = mixer.strip(`bus${bus}`)?.name;
  return name ? `Bus ${bus} · ${name}` : `Bus ${bus}`;
}

export function sourceName(from: number | null): string {
  return from === null ? "Principal" : busName(from);
}

class LinksStore {
  busy = $state(false);
  error = $state<string | null>(null);
  done = $state("");

  get all(): Link[] {
    return settings.values.links;
  }

  /** A quien sigue este bus. */
  of(bus: number): Link | undefined {
    return this.all.find((link) => link.bus === bus);
  }

  followers(bus: number): Link[] {
    return this.all.filter((link) => link.from === bus);
  }

  /** La app no los recuerda al arrancar: se los dice este equipo. */
  async restore(): Promise<void> {
    await this.#run("", () => mixerClient.setLinks($state.snapshot(this.all)));
  }

  /** Lo que impide escribir en `to` desde `from`; `null` si se puede. */
  blocked(from: number | null | undefined, to: number[]): string | null {
    const bus = to.find((b) => this.of(b)?.mode === "exact" && this.of(b)?.from !== from);
    if (bus === undefined) return null;
    return `${busName(bus)} copia a ${sourceName(this.of(bus)!.from)}. Suéltalo antes.`;
  }

  /** Por que no se pueden enlazar; `null` si se puede. */
  unlinkable(from: number | null, to: number[]): string | null {
    const leads = to.some((bus) => this.followers(bus).length > 0);
    if (leads || (from !== null && this.of(from))) {
      return "Un bus no puede mandar y seguir a la vez. Suelta antes el otro enlace.";
    }
    return null;
  }

  async link(from: number | null, to: number[], mode: Link["mode"]): Promise<void> {
    const next = [
      ...$state.snapshot(this.all).filter((link) => !to.includes(link.bus)),
      ...to.map((bus) => ({ bus, from, mode })),
    ];
    await this.#run("Enlazado. Lo verás marcado en cada bus.", async () => {
      await this.#replace(next);
      // Una copia exacta empieza siendo igual.
      if (mode === "exact") await mixerClient.copyMix(from, to, false);
    });
  }

  async unlink(bus: number): Promise<void> {
    const next = $state.snapshot(this.all).filter((link) => link.bus !== bus);
    await this.#run("Enlace suelto.", () => this.#replace(next));
  }

  async copy(from: number | null, to: number[]): Promise<void> {
    await this.#run("Copiado. El destino queda en mute por seguridad.", () =>
      mixerClient.copyMix(from, to, true),
    );
  }

  async reset(to: number[]): Promise<void> {
    await this.#run("Destino a cero.", () => mixerClient.resetMix(to));
  }

  async #replace(links: Link[]): Promise<void> {
    await mixerClient.setLinks(links);
    settings.set("links", links);
  }

  async #run(done: string, action: () => Promise<void>): Promise<void> {
    this.busy = true;
    this.error = null;
    this.done = "";
    try {
      await action();
      this.done = done;
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.busy = false;
    }
  }
}

export const links = new LinksStore();
