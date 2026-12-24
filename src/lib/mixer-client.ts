// Unico modulo que habla con el backend (invoke/listen). Los componentes y
// stores nunca llaman a Tauri directamente (CLAUDE.md, regla 6). En el movil de
// un musico no hay Tauri: las mismas ordenes van por WebSocket (spec 076).

import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { sendNotification } from "@tauri-apps/plugin-notification";
import { RemoteLink, type Hello, type RemoteHandlers } from "./remote";
import type {
  GainAdvice,
  GainReading,
  BusLevel,
  Surround,
  JournalRecord,
  RecallScope,
  ScopeItemId,
  ScopePresetId,
  ScopeResult,
  Applied,
  ChannelState,
  Copies,
  CopySummary,
  Difference,
  EffectState,
  FxParamState,
  FxSendState,
  InsertState,
  Link,
  LinkedParam,
  CutResult,
  Heard,
  MacroStep,
  MasterEq,
  RoomProposal,
  Ran,
  MeterBlock,
  Meters,
  MixerEvent,
  OutputKind,
  Route,
  MixerInfo,
  Nudge,
  ParamBlock,
  ParamValue,
  Problem,
  Scene,
  SendState,
  ServerInfo,
  Setting,
  UpdateStatus,
  SentGain,
} from "./types";

export { Denied, type Hello } from "./remote";
export type { UnlistenFn };

const MIXER_EVENT = "mixer-event";
const METERS_EVENT = "mixer-meters";
const FEEDBACK_EVENT = "feedback";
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
  /** `gesture` distingue un arrastre del siguiente, para los grupos. */
  setFader(id: string, value: number, gesture: number): Promise<number | null> {
    return invoke("set_fader", { id, value, gesture });
  },

  toggleMute(id: string): Promise<boolean> {
    return invoke("toggle_mute", { id });
  },

  setName(id: string, name: string): Promise<void> {
    return invoke("set_name", { id, name });
  },

  /** Devuelve la ganancia enviada, redondeada al paso de la mesa. */
  setGain(id: string, db: number, assist: boolean): Promise<SentGain> {
    return invoke("set_gain", { id, db, assist });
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

  /** Spec 063. */
  runSteps(steps: MacroStep[]): Promise<Ran> {
    return invoke("run_steps", { steps });
  },

  /** Spec 061. La app los mantiene mientras esta abierta. */
  setGroups(groups: { members: string[]; linked: LinkedParam[] }[]): Promise<void> {
    return remote ? Promise.resolve() : invoke("set_groups", { groups });
  },

  moveGroup(
    group: number,
    ids: string[],
    from: number,
    to: number,
    gesture: number,
  ): Promise<number | null> {
    return invoke("move_group", { group, ids, from, to, gesture });
  },

  setGroupMute(ids: string[], muted: boolean): Promise<void> {
    return invoke("set_group_mute", { ids, muted });
  },

  setGroupSolo(ids: string[], on: boolean): Promise<void> {
    return invoke("set_group_solo", { ids, on });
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

  /** Spec 078. */
  adviseGains(readings: GainReading[]): Promise<GainAdvice[]> {
    return invoke("advise_gains", { readings });
  },

  /** Spec 066. `front` y `rear` son el bus impar de cada pareja. */
  getSurround(id: string, front: number, rear: number): Promise<Surround> {
    return invoke("get_surround", { id, front, rear });
  },

  placeSurround(
    id: string,
    front: number,
    rear: number,
    x: number,
    depth: number,
    levelDb: number,
    gesture: number,
  ): Promise<BusLevel[]> {
    return invoke("place_surround", { id, front, rear, x, depth, levelDb, gesture });
  },

  getBusSends(bus: number): Promise<SendState[]> {
    return invoke("get_bus_sends", { bus });
  },

  /** Devuelve lo que se ha puesto, que en un movil puede tener tope. */
  async setSendLevel(
    id: string,
    bus: number,
    value: number,
    gesture: number,
  ): Promise<{ level: number; db: number | null }> {
    const out = await invoke("set_send_level", { id, bus, value, gesture });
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

  /** La tira que analiza el espectro (spec 075). La mesa analiza una sola. */
  setAnalyzer(id: string): Promise<void> {
    return invoke("set_analyzer", { id });
  },

  /** Bloques de medidores que se quieren recibir; sustituye a los anteriores. */
  watchMeters(blocks: MeterBlock[]): Promise<void> {
    return invoke("watch_meters", { blocks });
  },

  /** Spec 102: notificacion del sistema, sin sonido. */
  notifySystem(title: string, body: string): void {
    if (remote) return;
    try {
      sendNotification({ title, body });
    } catch {
      // Sin notificaciones, el aviso sigue en la campana.
    }
  },
  onMeters(handler: (meters: Meters) => void): Promise<UnlistenFn> {
    // El movil de un musico no los recibe.
    if (remote) return Promise.resolve(() => {});
    return listen<Meters>(METERS_EVENT, (e) => handler(e.payload));
  },

  /** Spec 064. Que senal se vigila; null deja de escuchar. */
  listenFeedback(id: string | null): Promise<void> {
    return invoke("listen_feedback", { id });
  },

  cutFeedback(id: string, hz: number, maxDb: number): Promise<CutResult> {
    return invoke("cut_feedback", { id, hz, maxDb });
  },

  /** Deshace un corte, sin tocar a nadie mas. */
  restoreCut(id: string, param: string, value: number): Promise<void> {
    return invoke("restore_cut", { id, param, value });
  },

  onFeedback(handler: (heard: Heard) => void): Promise<UnlistenFn> {
    if (remote) return Promise.resolve(() => {});
    return listen<Heard>(FEEDBACK_EVENT, (e) => handler(e.payload));
  },

  /** Spec 065. */
  getMasterEq(): Promise<MasterEq> {
    return invoke("get_master_eq");
  },

  switchMasterEq(on: boolean): Promise<void> {
    return invoke("switch_master_eq", { on });
  },

  setMasterEq(eq: MasterEq): Promise<void> {
    return invoke("set_master_eq", { eq });
  },

  proposeRoomEq(floor: number[], noise: number[], warm: boolean): Promise<RoomProposal> {
    return invoke("propose_room_eq", { floor, noise, warm });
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

  /** `null` si la mesa no lo dice. */
  getRecallScope(number: number): Promise<RecallScope | null> {
    return invoke("get_recall_scope", { number });
  },

  setRecallScope(number: number, item: ScopeItemId, on: boolean): Promise<ScopeResult> {
    return invoke("set_recall_scope", { number, item, on });
  },

  applyScopePreset(number: number, preset: ScopePresetId): Promise<ScopeResult> {
    return invoke("apply_scope_preset", { number, preset });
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

  /** La mesa de ahora en el formato de las copias, sin guardarla. */
  readCopy(): Promise<string> {
    return invoke("read_copy");
  },

  /** `false` si no se ha guardado por ser igual que la ultima. */
  saveAutoCopy(content: string): Promise<boolean> {
    return invoke("save_auto_copy", { content });
  },

  getJournal(): Promise<JournalRecord[]> {
    return invoke("get_journal");
  },

  listCopies(): Promise<Copies> {
    return invoke("list_copies");
  },

  /** Lee la mesa entera y la guarda. Devuelve cuantos valores faltan. */
  saveCopy(name: string, overwrite: boolean): Promise<number> {
    return invoke("save_copy", { name, overwrite });
  },

  openCopy(name: string, auto = false): Promise<string> {
    return invoke("open_copy", { name, auto });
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

  getChannelFxSends(id: string): Promise<FxSendState[]> {
    return invoke("get_channel_fx_sends", { id });
  },

  /** Quien manda a un efecto. */
  getFxSends(fx: number): Promise<FxSendState[]> {
    return invoke("get_fx_sends", { fx });
  },

  /** Devuelve los dB resultantes (null = -inf). */
  setFxSendLevel(id: string, fx: number, value: number, gesture: number): Promise<number | null> {
    return invoke("set_fx_send_level", { id, fx, value, gesture });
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

  /** Lo que sale por las salidas de un tipo (specs 055 a 057). */
  getRoutes(kind: OutputKind): Promise<Route[]> {
    return invoke("get_routes", { kind });
  },

  setRoute(kind: OutputKind, number: number, source: number): Promise<Route> {
    return invoke("set_route", { kind, number, source });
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

  musicianForgetAll(): Promise<void> {
    return invoke("musician_forget_all");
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
