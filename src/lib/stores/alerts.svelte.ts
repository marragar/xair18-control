// Spec 102: lo que va mal, se este en la pantalla que se este. Reune el detector
// de acoples, los mensajes de los musicos y el Vigilante, y nota que la mesa no
// responde porque dejan de llegar los medidores.

import { STRIP_COLORS } from "../colors";
import { errorMessage, mixerClient } from "../mixer-client";
import { PROBLEMS } from "../notices";
import { displayName } from "../strips";
import { formatValue } from "../units";
import { STEP_DB, warningFor, WARNINGS, type WarningKind } from "../watch";
import { feedback, sourceName } from "./feedback.svelte";
import { mixer } from "./mixer.svelte";
import { nav } from "./nav.svelte";
import { params } from "./params.svelte";
import { scenes } from "./scenes.svelte";
import { server } from "./server.svelte";
import { settings } from "./settings.svelte";
import { watch } from "./watch.svelte";

/** Sin medidores este tiempo, la mesa no responde. */
const LOST_MS = 3000;
const TICK_MS = 500;
/** Lo que se recuerda un acople sin volver a oirlo. */
const HOWL_MS = 5000;
/** Por turnos se tarda en volver a la misma senal. */
const HOWL_TURNS_MS = 25_000;
/** Tras cortar, lo que se tarda en ver si basta. */
const AFTER_CUT_MS = 3000;
/** Cada cuanto se insiste en leer un previo que no llega. */
const RETRY_MS = 5000;
const VIBRATE_MS = 200;

export interface Alert {
  key: string;
  kind: "howl" | "musician" | "join" | "lost" | WarningKind;
  urgent: boolean;
  title: string;
  detail: string;
  color: string;
  look: () => void;
  action: { label: string; run: () => void; disabled?: boolean } | null;
}

/** Que ajuste apaga cada tipo. */
const SETTING = {
  howl: "alertFeedback",
  musician: "alertMusicians",
  join: "alertJoins",
  lost: "alertLost",
  clip: "alertClip",
  silent: "alertSilent",
  muted: "alertMuted",
} as const;

const hueOf = (color: number) => (STRIP_COLORS[color] ?? STRIP_COLORS[0]).hue;

const clock = (at: number) =>
  new Date(at).toLocaleTimeString("es", { hour: "2-digit", minute: "2-digit" });

const NEWCOMER = { phone: "Móvil nuevo", tablet: "Tablet nueva", computer: "Ordenador nuevo" };

interface Latched {
  id: string;
  hz: number;
  growing: boolean;
  at: number;
}

class AlertsStore {
  /** La mesa ha dejado de responder. */
  lost = $state(false);
  /** Los acoples que urgen, por senal y frecuencia, aunque ya se escuche otra. */
  #howls = $state.raw<Record<string, Latched>>({});
  /** Acoples recien cortados, hasta cuando no se vuelven a avisar. */
  #cut = new Map<string, number>();
  #dismissed = $state.raw<ReadonlySet<string>>(new Set());
  #all = $derived.by(() => this.#build());

  readonly list = $derived(this.#all.filter((a) => !this.#dismissed.has(a.key)));
  readonly urgent = $derived(this.list.filter((a) => a.urgent));
  /** El que salta encima de lo que se este viendo. */
  readonly popup = $derived(
    settings.values.feedbackMode === "auto" ? undefined : this.list.find((a) => a.kind === "howl"),
  );

  dismiss(key: string): void {
    this.#dismissed = new Set([...this.#dismissed, key]);
  }

  dismissAll(): void {
    this.#dismissed = new Set(this.#all.map((a) => a.key));
  }

  /** Vigila hasta que se llame a la funcion devuelta. */
  start(): () => void {
    const unwatch = watch.start();
    /** Previos pedidos: cuando y como desistir. */
    const reads = new Map<string, { at: number; forget: () => void }>();
    /** Lo que ya se ha notificado. */
    let known = new Set<string>();
    const tick = () => {
      this.#checkDesk();
      this.#latchHowls();
      // Sin saber de donde viene la entrada no se puede ofrecer bajar la ganancia.
      for (const { kind, key } of this.#all) {
        const id = key.slice(key.indexOf(":") + 1);
        if (kind !== "clip" || params.get(id, "usb.input")) continue;
        const now = performance.now();
        if (now - (reads.get(id)?.at ?? -RETRY_MS) >= RETRY_MS) {
          reads.set(id, { at: now, forget: params.load(id, "preamp") });
        }
      }
      const keys = new Set(this.#all.map((a) => a.key));
      // Lo que se arregla se olvida: si vuelve a pasar, se avisa otra vez.
      const kept = [...this.#dismissed].filter((key) => keys.has(key));
      if (kept.length !== this.#dismissed.size) this.#dismissed = new Set(kept);
      const fresh = this.list.filter((a) => !known.has(a.key));
      known = keys;
      if (fresh.length) this.#announce(fresh);
    };
    const timer = setInterval(tick, TICK_MS);
    return () => {
      clearInterval(timer);
      unwatch();
      for (const { forget } of reads.values()) forget();
      this.lost = false;
      this.#howls = {};
      this.#cut.clear();
      this.#dismissed = new Set();
    };
  }

  #checkDesk(): void {
    const last = watch.lastFrame;
    const lost = last !== null && performance.now() - last > LOST_MS;
    if (lost === this.lost) return;
    this.lost = lost;
    if (lost) return;
    // Entretanto han podido cambiar cosas, o haberse reiniciado.
    watch.reset();
    void scenes.reread().catch((e) => (mixer.error = errorMessage(e)));
  }

  #latchHowls(): void {
    const now = performance.now();
    const keep = settings.values.feedbackSource === "turns" ? HOWL_TURNS_MS : HOWL_MS;
    const next: Record<string, Latched> = {};
    if (feedback.on) {
      for (const [key, howl] of Object.entries(this.#howls)) {
        if (now - howl.at < keep) next[key] = howl;
      }
      const id = feedback.channel;
      for (const { hz, growing, urgent } of id ? feedback.howls : []) {
        // Por tercios de octava: el mismo acople baila un poco.
        const key = `howl:${id}:${Math.round(3 * Math.log2(hz / 20))}`;
        if (urgent && now >= (this.#cut.get(key) ?? 0)) next[key] = { id: id!, hz, growing, at: now };
      }
    }
    this.#howls = next;
  }

  #build(): Alert[] {
    const out: Alert[] = [];
    if (this.lost) {
      out.push({
        key: "lost",
        kind: "lost",
        urgent: true,
        title: "La mesa no responde",
        detail: "Comprueba la red y que siga encendida",
        color: "var(--ro)",
        look: () => nav.openConnection(),
        action: null,
      });
    }
    for (const [key, howl] of Object.entries(this.#howls)) out.push(this.#howl(key, howl));
    for (const notice of server.info?.notices ?? []) {
      const strip = mixer.strip(`bus${notice.bus}`);
      out.push({
        key: `musician:${notice.id}`,
        kind: "musician",
        urgent: true,
        title: `${strip?.name || `Bus ${notice.bus}`}: ${PROBLEMS[notice.kind].toLowerCase()}`,
        detail: `Aviso del músico, a las ${clock(notice.at)}`,
        color: hueOf(strip?.color ?? 0),
        look: () => nav.go("musicians"),
        action: null,
      });
    }
    // Spec 157. No urge: al empezar entran todos.
    for (const device of server.info?.devices ?? []) {
      if (device.joined === null) continue;
      const strip = mixer.strip(`bus${device.bus}`);
      out.push({
        key: `join:${device.id}`,
        kind: "join",
        urgent: false,
        title: `${NEWCOMER[device.kind]} en ${strip?.name || `Bus ${device.bus}`}`,
        detail: `Ha entrado a las ${clock(device.joined)}`,
        color: hueOf(strip?.color ?? 0),
        look: () => {
          nav.monitorBus = device.bus;
          nav.go("musicians");
        },
        action: null,
      });
    }
    // Sin mesa, lo ultimo oido de los canales ya no vale.
    if (!this.lost) out.push(...this.#channels());
    return out.filter((a) => settings.values[SETTING[a.kind]]);
  }

  #howl(key: string, { id, hz, growing }: Latched): Alert {
    return {
      key,
      kind: "howl",
      urgent: true,
      title: `Posible acople en ${sourceName(id)}`,
      detail: `${formatValue(hz, "Hz")}, ${growing ? "sube sin parar" : "suena muy fuerte"}`,
      color: "var(--ro)",
      look: () => {
        nav.tool = "feedback";
        nav.go("tools");
      },
      action:
        settings.values.feedbackMode === "auto"
          ? null
          : { label: `Cortar ${STEP_DB} dB`, run: () => void this.#cutHowl(key, id, hz) },
    };
  }

  async #cutHowl(key: string, id: string, hz: number): Promise<void> {
    // Se quita ya; si sigue sonando, vuelve.
    this.#cut.set(key, performance.now() + AFTER_CUT_MS);
    const { [key]: _, ...others } = this.#howls;
    this.#howls = others;
    // Si no se puede cortar, hay que decir por que.
    if (!(await feedback.cut(id, hz))) mixer.error = feedback.message;
  }

  #channels(): Alert[] {
    const out: Alert[] = [];
    for (const strip of mixer.channels) {
      const heard = watch.heard[strip.id];
      const kind = heard && warningFor(heard, strip);
      if (!kind) continue;
      const name = displayName(strip);
      const source = params.get(strip.id, "usb.input")?.value;
      const gain = source !== undefined && watch.hasGain(strip.id, strip.gain);
      out.push({
        key: `${kind}:${strip.id}`,
        kind,
        urgent: false,
        title: `${name} ${WARNINGS[kind].title}`,
        detail:
          kind === "clip" && source !== undefined && !gain
            ? WARNINGS.clip.noGain
            : WARNINGS[kind].hint,
        color: hueOf(strip.color),
        look: () => nav.openChannel(strip.id),
        action:
          kind === "muted"
            ? { label: "Abrir", run: () => watch.open(strip.id) }
            : kind === "clip" && gain
              ? {
                  label: "Bajar",
                  run: () => watch.lower(strip.id, strip.gain ?? 0),
                  disabled: settings.values.concert,
                }
              : null,
      });
    }
    return out;
  }

  #announce(fresh: Alert[]): void {
    if (settings.values.alertVibrate && fresh.some((a) => a.urgent)) {
      navigator.vibrate?.(VIBRATE_MS);
    }
    const background = document.hidden || !document.hasFocus();
    if (!settings.values.alertSystem || !background) return;
    // Varios a la vez, en una sola notificacion.
    const [first] = fresh;
    if (fresh.length === 1) mixerClient.notifySystem(first.title, first.detail);
    else {
      const titles = fresh.slice(0, 3).map((a) => a.title);
      mixerClient.notifySystem(`${fresh.length} avisos`, titles.join(". "));
    }
  }
}

export const alerts = new AlertsStore();
