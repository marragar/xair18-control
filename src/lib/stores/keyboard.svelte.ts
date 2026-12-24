// Que hace cada atajo de teclado (spec 072).

import { shortcutOf, type ActionId } from "../shortcuts";
import { hasFxSends, hasSends, LAYERS, layerStrips } from "../strips";
import type { ChannelState } from "../types";
import { groups } from "./groups.svelte";
import { history } from "./history.svelte";
import { mixer } from "./mixer.svelte";
import { nav } from "./nav.svelte";
import { settings } from "./settings.svelte";

/** En moviles y tabletas no hay atajos. */
export const hasKeyboard = !/Android|iPhone|iPad/.test(navigator.userAgent);

/** Las que se repiten al dejar la tecla pulsada. */
const REPEATS: ActionId[] = ["previous", "next", "faderUp", "faderDown"];

/** Las tiras entre las que se pasa, segun lo que se ve. */
function strips(): ChannelState[] {
  if (nav.section === "channel") return mixer.channels;
  if (nav.section !== "mix") return [];
  return layerStrips(nav.layer, mixer.channels, groups.chosen(nav.layer));
}

function step(by: number): void {
  const ids = strips().map((c) => c.id);
  if (!ids.length) return;
  const at = ids.indexOf(nav.selected);
  // La primera vez solo se marca la que ya estaba elegida.
  if (nav.section === "mix" && !nav.marked && at >= 0) nav.marked = true;
  else nav.mark(at < 0 ? ids[0] : ids[(at + by + ids.length) % ids.length]);
}

/** La tira elegida, si se ve cual es. Si no, la marca y no devuelve nada. */
function target(): ChannelState | undefined {
  const strip = strips().find((c) => c.id === nav.selected);
  if (nav.section === "channel") return strip;
  if (strip && nav.marked) return strip;
  step(0);
  return undefined;
}

function moveFader(sign: number): void {
  const strip = target();
  if (!strip) return;
  const by = sign * settings.fineStep;
  const moved = (value: number) => Math.min(1, Math.max(0, value + by));
  // Los faders de Mezcla pueden ser los envios a un bus o a un efecto (specs 027 y 028).
  const to = nav.section === "mix" ? nav.sendTo : null;
  if (to?.kind === "bus" && hasSends(strip.id)) {
    const send = mixer.send(strip.id, to.n);
    if (send) mixer.setSendLevel(strip.id, to.n, moved(send.level));
  } else if (to?.kind === "fx" && hasFxSends(strip.id)) {
    const send = mixer.fxSend(strip.id, to.n);
    if (send) mixer.setFxSendLevel(strip.id, to.n, moved(send.level));
  } else {
    mixer.setFader(strip.id, moved(strip.fader));
  }
}

function nextLayer(): void {
  const at = LAYERS.findIndex((layer) => layer.id === nav.layer);
  nav.layer = LAYERS[(at + 1) % LAYERS.length].id;
}

const RUN: Record<ActionId, () => void> = {
  previous: () => step(-1),
  next: () => step(1),
  faderUp: () => moveFader(1),
  faderDown: () => moveFader(-1),
  mute: () => {
    const strip = target();
    if (strip) void mixer.toggleMute(strip.id);
  },
  solo: () => {
    const strip = target();
    if (strip && strip.solo !== null) void mixer.toggleSolo(strip.id);
  },
  undo: () => history.undo(),
  clearSolos: () => void mixer.clearSolos(),
  layer: () => nav.section === "mix" && nextLayer(),
  goMix: () => nav.go("mix"),
  goChannel: () => nav.go("channel"),
  goMonitors: () => nav.go("monitors"),
  goMeters: () => nav.go("meters"),
  goSettings: () => nav.go("settings"),
};

/** Si ahora mismo se escribe o se elige de una lista. */
function typing(target: EventTarget | null): boolean {
  if (target instanceof HTMLInputElement) return target.type !== "range";
  return target instanceof HTMLSelectElement || target instanceof HTMLTextAreaElement;
}

export function runShortcut(e: KeyboardEvent): void {
  if (!hasKeyboard || !settings.values.useShortcuts) return;
  // Un control ya ha usado esta tecla.
  if (e.defaultPrevented || typing(e.target)) return;
  const pressed = shortcutOf(e);
  if (!pressed) return;
  const shortcuts = settings.values.shortcuts;
  const action = (Object.keys(shortcuts) as ActionId[]).find((id) => shortcuts[id] === pressed);
  if (!action) return;
  e.preventDefault();
  if (!e.repeat || REPEATS.includes(action)) RUN[action]();
}
