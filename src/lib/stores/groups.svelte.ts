// Spec 061: grupos de canales y "elegir varios". La mesa no sabe de ellos: los
// guarda este equipo y los mantiene la app mientras esta abierta.

import { LatestSender } from "../latest";
import { errorMessage, mixerClient } from "../mixer-client";
import type { LayerId } from "../strips";
import type { Group, LinkedParam } from "../types";
import { history } from "./history.svelte";
import { mixer } from "./mixer.svelte";
import { nav } from "./nav.svelte";
import { settings } from "./settings.svelte";

export const LINKED_TITLES: Record<LinkedParam, string> = {
  fader: "Fader",
  sends: "Envíos",
  mute: "Mute",
  solo: "Solo",
  pan: "Panorama",
  gate: "Gate",
  comp: "Compresor",
  eq: "EQ y low-cut",
};

/** Lo que comparte un grupo recien creado. */
const DEFAULT_LINKED: LinkedParam[] = ["fader", "mute", "solo"];
/** "Elegir varios" solo comparte el volumen. */
const PICKED_LINKED: LinkedParam[] = ["fader", "sends"];

class GroupsStore {
  /** Si al tocar una tira se elige en vez de abrirla. */
  picking = $state(false);
  /** Las elegidas en "Elegir varios". */
  picked = $state<string[]>([]);
  #sender = new LatestSender((e) => (mixer.error = errorMessage(e)));

  constructor() {
    mixer.onRelease = (id) => {
      if (this.picked.includes(id)) void this.release();
    };
    // Deshacer un movimiento de varios vuelve a juntarlos mientras tanto.
    mixer.wrapRestore = (id, key, restore) => {
      if (!this.picked.includes(id)) return restore;
      const together = [...this.picked];
      return () => void this.#again(together, key, restore);
    };
  }

  get all(): Group[] {
    return settings.values.groups;
  }

  get(id: number | null): Group | undefined {
    return this.all.find((group) => group.id === id);
  }

  /** Las tiras elegidas para una capa: las de "Mi capa" o las del grupo abierto. */
  chosen(layer: LayerId): string[] {
    if (layer !== "groups") return settings.values.myLayer;
    return this.get(nav.group)?.members ?? [];
  }

  /** La app no los recuerda al arrancar: se los dice este equipo. */
  async restore(): Promise<void> {
    await this.#push();
  }

  add(): number {
    const id = Math.max(0, ...this.all.map((group) => group.id)) + 1;
    const group: Group = {
      id,
      name: `Grupo ${id}`,
      color: 6,
      symbol: "",
      members: [],
      linked: [...DEFAULT_LINKED],
      level: 0.75,
      db: 0,
    };
    this.#save([...this.all, group]);
    return id;
  }

  update(id: number, patch: Partial<Omit<Group, "id">>): void {
    const groups = this.all.map((group) => (group.id === id ? { ...group, ...patch } : group));
    // Moverlo o cambiarle el nombre no cambia a quien arrastra.
    if (patch.members || patch.linked) this.#save(groups);
    else settings.set("groups", groups);
  }

  remove(id: number): void {
    this.#save(this.all.filter((group) => group.id !== id));
    if (nav.group === id) nav.group = null;
  }

  pick(id: string): void {
    this.picked = this.picked.includes(id)
      ? this.picked.filter((other) => other !== id)
      : [...this.picked, id];
    void this.#push();
  }

  async release(): Promise<void> {
    this.picking = false;
    this.picked = [];
    await this.#push();
  }

  /** El fader del grupo: sus canales se mueven los mismos dB. */
  setLevel(id: number, level: number): void {
    const group = this.get(id);
    if (!group || group.level === level) return;
    const from = group.level;
    history.record({
      key: `groupfader:${id}`,
      label: `fader del grupo ${group.name}`,
      after: level,
      current: () => this.get(id)?.level,
      restore: () => this.setLevel(id, from),
      continuous: true,
    });
    this.update(id, { level });
    const gesture = mixer.gesture();
    // Desde donde esta la mesa: si llegan varios mientras se envia uno, se salta al ultimo.
    if (!this.#sent.has(id)) this.#sent.set(id, from);
    void this.#sender.send(`${id}`, async () => {
      const group = this.get(id);
      const start = this.#sent.get(id);
      if (!group || start === undefined || start === group.level) return;
      const to = group.level;
      this.#sent.set(id, to);
      try {
        const db = await mixerClient.moveGroup(id, [...group.members], start, to, gesture);
        if (this.get(id)?.level === to) this.update(id, { db });
      } finally {
        if (this.get(id)?.level === to) this.#sent.delete(id);
      }
    });
  }

  /** Por donde va la mesa en cada grupo que se esta enviando. */
  #sent = new Map<number, number>();

  muted(group: Group): boolean {
    return this.#all(group, (strip) => strip.muted);
  }

  soloed(group: Group): boolean {
    return this.#all(group, (strip) => strip.solo !== false, (strip) => strip.solo !== null);
  }

  #all(
    group: Group,
    test: (strip: NonNullable<ReturnType<typeof mixer.strip>>) => boolean,
    only: (strip: NonNullable<ReturnType<typeof mixer.strip>>) => boolean = () => true,
  ): boolean {
    const strips = group.members
      .map((id) => mixer.strip(id))
      .filter((strip) => strip !== undefined && only(strip));
    return strips.length > 0 && strips.every((strip) => test(strip!));
  }

  toggleMute(id: number): void {
    const group = this.get(id);
    if (!group) return;
    const on = !this.muted(group);
    const changed = group.members.filter((m) => {
      const strip = mixer.strip(m);
      return strip !== undefined && strip.muted !== on;
    });
    history.record({
      key: `groupmute:${id}`,
      label: `mute del grupo ${group.name}`,
      after: on,
      current: () => {
        const now = this.get(id);
        return now && this.muted(now);
      },
      restore: () => void this.#mute(changed, !on),
    });
    void this.#mute(changed, on);
  }

  async #mute(ids: string[], on: boolean): Promise<void> {
    for (const id of ids) {
      const strip = mixer.strip(id);
      if (strip) strip.muted = on;
    }
    try {
      await mixerClient.setGroupMute(ids, on);
    } catch (e) {
      mixer.error = errorMessage(e);
      await mixer.refresh();
    }
  }

  async toggleSolo(id: number): Promise<void> {
    const group = this.get(id);
    if (!group) return;
    const on = !this.soloed(group);
    for (const member of group.members) {
      const strip = mixer.strip(member);
      if (strip && strip.solo !== null) strip.solo = on;
    }
    try {
      await mixerClient.setGroupSolo([...group.members], on);
    } catch (e) {
      mixer.error = errorMessage(e);
      await mixer.refresh();
    }
  }

  async #again(together: string[], key: string, restore: () => void): Promise<void> {
    this.picked = together;
    await this.#push();
    history.quietly(restore);
    await mixer.idle(key);
    await this.release();
  }

  #save(groups: Group[]): void {
    settings.set("groups", groups);
    void this.#push();
  }

  async #push(): Promise<void> {
    const groups = this.all.map(({ members, linked }) => ({
      members: [...members],
      linked: [...linked],
    }));
    if (this.picked.length > 1) {
      groups.push({ members: [...this.picked], linked: PICKED_LINKED });
    }
    try {
      await mixerClient.setGroups(groups);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }
}

export const groups = new GroupsStore();
