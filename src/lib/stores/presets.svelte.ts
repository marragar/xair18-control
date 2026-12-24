// Presets propios, guardados en el dispositivo, y como se aplican (spec 074).

import { blockOf, inPresets, PRESET_BLOCKS, type Preset, type PresetBlock } from "../presets";
import { stripTitle } from "../strips";
import type { ParamBlock } from "../types";
import { mixer } from "./mixer.svelte";
import { params } from "./params.svelte";

const KEY = "xair-control.presets";

function isPreset(value: unknown): value is Preset {
  if (typeof value !== "object" || value === null) return false;
  const { name, values } = value as Partial<Preset>;
  return (
    typeof name === "string" &&
    typeof values === "object" &&
    values !== null &&
    Object.values(values).every((v) => typeof v === "number" && Number.isFinite(v))
  );
}

function load(): Preset[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(saved) ? saved.filter(isPreset) : [];
  } catch {
    return [];
  }
}

class PresetsStore {
  own = $state.raw<Preset[]>(load());

  #keep(own: Preset[]): void {
    this.own = own;
    try {
      localStorage.setItem(KEY, JSON.stringify(own));
    } catch {
      mixer.error = "No se ha podido guardar en este dispositivo.";
    }
  }

  /** Guarda los bloques de una tira. Con un nombre que ya existe, lo sustituye. */
  async save(name: string, id: string, blocks: ParamBlock[]): Promise<void> {
    await params.ensure(id, blocks);
    const values: Preset["values"] = {};
    for (const { param, value } of params.of(id)) {
      const block = blockOf(param);
      if (block && blocks.includes(block) && inPresets(param)) values[param] = value;
    }
    if (!Object.keys(values).length) return;
    const others = this.own.filter((p) => p.name !== name);
    this.#keep([...others, { name, values }].sort((a, b) => a.name.localeCompare(b.name)));
  }

  remove(name: string): void {
    this.#keep(this.own.filter((p) => p.name !== name));
  }

  async apply(preset: Preset, id: string, blocks: ParamBlock[]): Promise<void> {
    const wanted = Object.entries(preset.values).filter(([param]) => {
      const block = blockOf(param);
      return block !== undefined && blocks.includes(block);
    });
    await params.apply(
      id,
      Object.fromEntries(wanted),
      `preset ${preset.name} en el ${stripTitle(id)}`,
    );
  }
}

export const presets = new PresetsStore();

/** Que bloques lleva un preset. */
export function presetBlocks(preset: Preset): PresetBlock[] {
  return PRESET_BLOCKS.filter((b) => Object.keys(preset.values).some((p) => blockOf(p) === b));
}
