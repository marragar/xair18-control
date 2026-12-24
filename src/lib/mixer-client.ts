// Unico modulo que habla con el backend (invoke/listen). Los componentes y
// stores nunca llaman a Tauri directamente (CLAUDE.md, regla 6). En el movil de
// un musico no hay Tauri: las mismas ordenes van por WebSocket (spec 076).

import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { RemoteLink, type Hello, type RemoteHandlers } from "./remote";
import type {
  ChannelState,
  EffectState,
  FxParamState,
  InsertState,
  FxSendState,
  Link,
  MixerEvent,
  MixerInfo,
  ParamValue,
  Nudge,
  Problem,
  SendState,
  ServerInfo,
  UpdateStatus,
} from "./types";

export { Denied, type Hello } from "./remote";
export type { UnlistenFn };

const MIXER_EVENT = "mixer-event";
const MUSICIANS_EVENT = "musicians-changed";

/** La pagina la ha servido la app a un navegador, no esta dentro de ella. */
const remote = !("__TAURI_INTERNALS__" in window);
const link = new RemoteLink();

function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  return remote ? (link.call(cmd, args) as Promise<T>) : tauriInvoke<T>(cmd, args);
}

export const mixerClient = {
  remote,

  /** Solo en el movil: presenta la invitacion. */
  join(token: string, handlers: RemoteHandlers): Promise<Hello> {
    return link.join(token, handlers);
  },

  discoverMixers(timeoutMs = 2000): Promise<MixerInfo[]> {
    return invoke("discover_mixers", { timeoutMs });
  },

  /** Pregunta a una IP concreta (spec 052). null = no hay mesa alli. */
  findMixer(ip: string, timeoutMs = 2000): Promise<MixerInfo | null> {
    return invoke("find_mixer", { ip, timeoutMs });
  },

  // La conexion con la mesa es del ordenador: el movil no la abre ni la cierra.
  connect(ip: string): Promise<void> {
    return remote ? Promise.resolve() : invoke("connect_mixer", { ip });
  },

  disconnect(): Promise<void> {
    return remote ? Promise.resolve() : invoke("disconnect_mixer");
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

  /** Devuelve lo que se ha puesto, que en un movil puede tener tope. */
  async setSendLevel(
    id: string,
    bus: number,
    value: number,
  ): Promise<{ level: number; db: number | null }> {
    const out = await invoke("set_send_level", { id, bus, value });
    return remote
      ? (out as { level: number; db: number | null })
      : { level: value, db: out as number | null };
  },

  /** `own` solo lo usa el ordenador: a un movil se lo dice el tecnico. */
  moreOfMe(bus: number, own: string[], up: boolean): Promise<Nudge> {
    return invoke("more_of_me", { bus, ids: own, up });
  },

  setSendTap(id: string, bus: number, tap: number): Promise<void> {
    return invoke("set_send_tap", { id, bus, tap });
  },

  getChannelFxSends(id: string): Promise<FxSendState[]> {
    return invoke("get_channel_fx_sends", { id });
  },

  /** Quien manda a un efecto. */
  getFxSends(fx: number): Promise<FxSendState[]> {
    return invoke("get_fx_sends", { fx });
  },

  /** Devuelve los dB resultantes (null = -inf). */
  setFxSendLevel(id: string, fx: number, value: number): Promise<number | null> {
    return invoke("set_fx_send_level", { id, fx, value });
  },

  setFxSendTap(id: string, fx: number, tap: number): Promise<void> {
    return invoke("set_fx_send_tap", { id, fx, tap });
  },

  getEffects(): Promise<EffectState[]> {
    return invoke("get_effects");
  },

  /** Carga un algoritmo (0..60) en un procesador. */
  setEffect(fx: number, effect: number): Promise<void> {
    return invoke("set_effect", { fx, effect });
  },

  getEffectParams(fx: number): Promise<FxParamState[]> {
    return invoke("get_effect_params", { fx });
  },

  setEffectParam(fx: number, param: number, value: ParamValue): Promise<void> {
    return invoke("set_effect_param", { fx, param, value });
  },

  getInserts(): Promise<InsertState[]> {
    return invoke("get_inserts");
  },

  setInsertSlot(id: string, slot: number): Promise<void> {
    return invoke("set_insert_slot", { id, slot });
  },

  setInsertOn(id: string, on: boolean): Promise<void> {
    return invoke("set_insert_on", { id, on });
  },

  /** Enlaza o suelta la pareja estereo de una entrada o un bus. */
  setStereoLink(id: string, linked: boolean): Promise<void> {
    return invoke("set_stereo_link", { id, linked });
  },

  // Spec 132: solo en el ordenador; el movil no actualiza nada.
  checkUpdate(): Promise<UpdateStatus> {
    return invoke("check_update");
  },

  installUpdate(): Promise<void> {
    return invoke("install_update");
  },

  serverStart(): Promise<ServerInfo> {
    return invoke("server_start");
  },

  serverStop(): Promise<void> {
    return invoke("server_stop");
  },

  serverStatus(): Promise<ServerInfo | null> {
    return invoke("server_status");
  },

  /** El codigo QR de `text` como imagen SVG (spec 077). */
  serverQr(text: string): Promise<string> {
    return invoke("server_qr", { text });
  },

  /** `ceiling` en dB; null = sin tope. */
  musicianRules(id: number, master: boolean, ceiling: number | null): Promise<void> {
    return invoke("musician_rules", { id, master, ceiling });
  },

  musicianPause(id: number, paused: boolean): Promise<void> {
    return invoke("musician_pause", { id, paused });
  },

  musicianRemove(id: number): Promise<void> {
    return invoke("musician_remove", { id });
  },

  musicianOwn(bus: number, ids: string[]): Promise<void> {
    return invoke("musician_own", { bus, ids });
  },

  /** Solo en el movil: avisa al tecnico; null retira el aviso (spec 101). */
  notifyTechnician(kind: Problem | null): Promise<void> {
    return invoke("notify", { kind });
  },

  setLinks(links: Link[]): Promise<void> {
    return invoke("set_links", { links });
  },

  copyMix(from: number | null, to: number[], mute: boolean): Promise<void> {
    return invoke("copy_mix", { from, to, mute });
  },

  resetMix(buses: number[]): Promise<void> {
    return invoke("reset_mix", { buses });
  },

  noticeSeen(id: number): Promise<void> {
    return invoke("notice_seen", { id });
  },

  /** Cambios en los avisos o permisos de los musicos. El movil no los recibe. */
  onMusiciansChanged(handler: () => void): Promise<UnlistenFn> {
    if (remote) return Promise.resolve(() => {});
    return listen(MUSICIANS_EVENT, () => handler());
  },

  onMixerEvent(handler: (event: MixerEvent) => void): Promise<UnlistenFn> {
    if (remote) return Promise.resolve(link.listen(handler));
    return listen<MixerEvent>(MIXER_EVENT, (e) => handler(e.payload));
  },
};

/** Los comandos devuelven el error como string. */
export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
