// Unico modulo que habla con el backend (invoke/listen). Los componentes y
// stores nunca llaman a Tauri directamente (CLAUDE.md, regla 6).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Applied,
  ChannelState,
  Copies,
  CopySummary,
  Difference,
  MeterBlock,
  Meters,
  MixerEvent,
  MixerInfo,
  ParamBlock,
  Scene,
  SendState,
  Setting,
} from "./types";

export type { UnlistenFn };

const MIXER_EVENT = "mixer-event";
const METERS_EVENT = "mixer-meters";

export const mixerClient = {
  discoverMixers(timeoutMs = 2000): Promise<MixerInfo[]> {
    return invoke("discover_mixers", { timeoutMs });
  },

  /** Pregunta a una IP concreta (spec 052). null = no hay mesa alli. */
  findMixer(ip: string, timeoutMs = 2000): Promise<MixerInfo | null> {
    return invoke("find_mixer", { ip, timeoutMs });
  },

  connect(ip: string): Promise<void> {
    return invoke("connect_mixer", { ip });
  },

  disconnect(): Promise<void> {
    return invoke("disconnect_mixer");
  },

  getStrips(): Promise<ChannelState[]> {
    return invoke("get_strips");
  },

  /** Devuelve los dB resultantes (null = -inf). */
  setFader(id: string, value: number): Promise<number | null> {
    return invoke("set_fader", { id, value });
  },

  toggleMute(id: string): Promise<boolean> {
    return invoke("toggle_mute", { id });
  },

  setName(id: string, name: string): Promise<void> {
    return invoke("set_name", { id, name });
  },

  /** Devuelve la ganancia enviada, redondeada al paso de la mesa. */
  setGain(id: string, db: number): Promise<number> {
    return invoke("set_gain", { id, db });
  },

  setPhantom(id: string, on: boolean): Promise<void> {
    return invoke("set_phantom", { id, on });
  },

  setSolo(id: string, on: boolean): Promise<void> {
    return invoke("set_solo", { id, on });
  },

  clearSolos(): Promise<void> {
    return invoke("clear_solos");
  },

  setPan(id: string, value: number): Promise<void> {
    return invoke("set_pan", { id, value });
  },

  setColor(id: string, color: number): Promise<void> {
    return invoke("set_color", { id, color });
  },

  getChannelSends(id: string): Promise<SendState[]> {
    return invoke("get_channel_sends", { id });
  },

  getBusSends(bus: number): Promise<SendState[]> {
    return invoke("get_bus_sends", { bus });
  },

  /** Devuelve los dB resultantes (null = -inf). */
  setSendLevel(id: string, bus: number, value: number): Promise<number | null> {
    return invoke("set_send_level", { id, bus, value });
  },

  setSendTap(id: string, bus: number, tap: number): Promise<void> {
    return invoke("set_send_tap", { id, bus, tap });
  },

  /** Bloques de medidores que se quieren recibir; sustituye a los anteriores. */
  watchMeters(blocks: MeterBlock[]): Promise<void> {
    return invoke("watch_meters", { blocks });
  },

  onMeters(handler: (meters: Meters) => void): Promise<UnlistenFn> {
    return listen<Meters>(METERS_EVENT, (e) => handler(e.payload));
  },

  getParams(id: string, block: ParamBlock): Promise<Setting[]> {
    return invoke("get_params", { id, block });
  },

  /** Valor en la unidad del parametro. Devuelve lo enviado, ya redondeado. */
  setParam(id: string, param: string, value: number): Promise<Setting> {
    return invoke("set_param", { id, param, value });
  },

  /** Como `setParam`, con la posicion 0..1 del control. */
  setParamPosition(id: string, param: string, position: number): Promise<Setting> {
    return invoke("set_param_position", { id, param, position });
  },

  /** Los 64 huecos de escena. */
  getSnapshots(): Promise<Scene[]> {
    return invoke("get_snapshots");
  },

  /** La ultima escena cargada o guardada. */
  getCurrentSnapshot(): Promise<Scene | null> {
    return invoke("get_current_snapshot");
  },

  loadSnapshot(number: number): Promise<void> {
    return invoke("load_snapshot", { number });
  },

  /** Devuelve el nombre que ha quedado en el hueco. */
  saveSnapshot(number: number, name: string): Promise<string> {
    return invoke("save_snapshot", { number, name });
  },

  /** Devuelve el nombre que ha quedado. */
  renameSnapshot(number: number, name: string): Promise<string> {
    return invoke("rename_snapshot", { number, name });
  },

  /** Devuelve el nombre que ha quedado: vacio si se ha borrado. */
  deleteSnapshot(number: number): Promise<string> {
    return invoke("delete_snapshot", { number });
  },

  listCopies(): Promise<Copies> {
    return invoke("list_copies");
  },

  /** Lee la mesa entera y la guarda. Devuelve cuantos valores faltan. */
  saveCopy(name: string, overwrite: boolean): Promise<number> {
    return invoke("save_copy", { name, overwrite });
  },

  openCopy(name: string): Promise<string> {
    return invoke("open_copy", { name });
  },

  /** Comprueba una copia sin tocar la mesa. */
  checkCopy(content: string): Promise<CopySummary> {
    return invoke("check_copy", { content });
  },

  applyCopy(content: string): Promise<Applied> {
    return invoke("apply_copy", { content });
  },

  /** El estado de ahora pasa a ser la referencia. Devuelve cuantos valores faltan. */
  rememberDesk(): Promise<number> {
    return invoke("remember_desk");
  },

  getDifferences(): Promise<Difference[]> {
    return invoke("get_differences");
  },

  restoreStrips(ids: string[]): Promise<Applied> {
    return invoke("restore_strips", { ids });
  },

  onMixerEvent(handler: (event: MixerEvent) => void): Promise<UnlistenFn> {
    return listen<MixerEvent>(MIXER_EVENT, (e) => handler(e.payload));
  },
};

/** Los comandos devuelven el error como string. */
export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
