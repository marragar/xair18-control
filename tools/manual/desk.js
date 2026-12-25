// Mesa simulada para el manual (spec 169): sustituye al backend de Tauri en el
// navegador, con una banda inventada. Contesta solo a las ordenes que usan los
// temas ya escritos; las que falten salen por la consola.
(() => {
  const options = window.__deskOptions ?? { found: true };

  const MIXER = { ip: "192.168.1.50", name: "XR18-Ensayo", model: "XR18", firmware: "1.19" };

  // Curva del fader de la mesa (docs/knowledge/protocol/fader-curve.md).
  function db(value) {
    if (value <= 0) return null;
    if (value >= 0.5) return value * 40 - 30;
    if (value >= 0.25) return value * 80 - 50;
    if (value >= 0.0625) return value * 160 - 70;
    return value * 480 - 90;
  }

  // nombre, color, fader y nivel medio de la senal (null = no llega nada)
  const INPUTS = [
    ["Voz", 3, 0.75, -14],
    ["Coro", 3, 0.66, -22],
    ["Guitarra", 2, 0.7, -18],
    ["Acústica", 2, 0.62, -24],
    ["Bajo", 4, 0.68, -15],
    ["Teclado", 6, 0.64, -20],
    ["Bombo", 1, 0.72, -12],
    ["Caja", 1, 0.69, -16],
    ["Charles", 1, 0.55, -28],
    ["Tom", 1, 0.6, -26],
    ["Goliat", 1, 0.6, -25],
    ["Aéreos", 1, 0.58, -27],
    ["", 0, 0, null],
    ["", 0, 0, null],
    ["", 0, 0, null],
    ["", 0, 0, null],
  ];
  const BUSES = ["Mon Voz", "Mon Guitarra", "Mon Bajo", "Mon Batería", "Mon Teclado", "Mon Coro"];
  // `sub`: ese bus alimenta un subgrave, con solo el bajo y el bombo.
  if (options.sub) BUSES[options.sub - 1] = "Sub";
  const RETURNS = ["Reverb", "Delay", "Chorus", ""];

  const signal = new Map();
  function strip(id, name, color, fader, level, extra = {}) {
    signal.set(id, level);
    return {
      id,
      name,
      color,
      fader,
      db: db(fader),
      muted: false,
      pan: 0.5,
      solo: id.startsWith("ch") ? false : null,
      linked: false,
      gain: null,
      phantom: null,
      ...extra,
    };
  }

  const strips = [
    ...INPUTS.map(([name, color, fader, level], i) =>
      strip(`ch${i + 1}`, name, color, fader, level, {
        gain: 24,
        phantom: name === "Aéreos",
        muted: name === "",
      }),
    ),
    strip("aux", "Música", 7, 0.5, null),
    ...RETURNS.map((name, i) => strip(`fx${i + 1}`, name, 5, name ? 0.6 : 0, name ? -30 : null)),
    ...BUSES.map((name, i) => strip(`bus${i + 1}`, name, 6, 0.72, -18)),
    strip("lr", "", 7, 0.75, -10, { solo: null }),
  ];
  const PANS = { Coro: 0.3, Guitarra: 0.18, Acústica: 0.82, Teclado: 0.68, Charles: 0.62,
    Tom: 0.4, Goliat: 0.66, Aéreos: 0.55 };
  for (const s of strips) if (PANS[s.name]) s.pan = PANS[s.name];
  const find = (id) => strips.find((s) => s.id === id);

  // Escalas de los parametros, copiadas de crates/domain/src/param.rs.
  const lin = (min, max, step) => ({ min, max, step });
  const log = (from, to, steps) => ({ from, to, steps, min: Math.min(from, to), max: Math.max(from, to) });
  const choice = (count) => ({ min: 0, max: count - 1, step: 1 });
  const onOff = choice(2);
  const audible = log(20, 20000, 200);
  const SCALES = {
    "usb.input": onOff, "lowcut.on": onOff, "lowcut.freq": log(20, 400, 100),
    "usb.trim": lin(-18, 18, 0.25), polarity: onOff,
    "gate.on": onOff, "gate.mode": choice(5), "gate.threshold": lin(-80, 0, 0.5),
    "gate.range": lin(3, 60, 1), "gate.attack": lin(0, 120, 1), "gate.hold": log(0.02, 2000, 100),
    "gate.release": log(5, 4000, 100), "gate.key": choice(23), "gate.filter.on": onOff,
    "gate.filter.type": choice(9), "gate.filter.freq": audible,
    "comp.on": onOff, "comp.mode": choice(2), "comp.detector": choice(2), "comp.envelope": choice(2),
    "comp.threshold": lin(-60, 0, 0.5), "comp.ratio": choice(12), "comp.knee": lin(0, 5, 1),
    "comp.makeup": lin(0, 24, 0.5), "comp.attack": lin(0, 120, 1), "comp.hold": log(0.02, 2000, 100),
    "comp.release": log(5, 4000, 100), "comp.auto": onOff, "comp.mix": lin(0, 100, 5),
    "comp.key": choice(23), "comp.filter.on": onOff, "comp.filter.type": choice(9),
    "comp.filter.freq": audible, "eq.on": onOff,
  };
  for (const n of [1, 2, 3, 4]) {
    SCALES[`eq.${n}.type`] = choice(6);
    SCALES[`eq.${n}.freq`] = audible;
    SCALES[`eq.${n}.gain`] = lin(-15, 15, 0.25);
    SCALES[`eq.${n}.q`] = log(10, 0.3, 71);
  }

  function setting(param, value) {
    const k = SCALES[param];
    if (k.from) {
      const position = Math.round((Math.log(value / k.from) / Math.log(k.to / k.from)) * k.steps) / k.steps;
      const rounded = k.from * (k.to / k.from) ** position;
      return { param, value: rounded, position, min: k.min, max: k.max };
    }
    const rounded = k.min + Math.round((value - k.min) / k.step) * k.step;
    return { param, value: rounded, position: (rounded - k.min) / (k.max - k.min), min: k.min, max: k.max };
  }

  const BLOCKS = {
    preamp: ["usb.input", "lowcut.on", "lowcut.freq", "usb.trim", "polarity"],
    gate: Object.keys(SCALES).filter((p) => p.startsWith("gate.")),
    comp: Object.keys(SCALES).filter((p) => p.startsWith("comp.")),
    eq: Object.keys(SCALES).filter((p) => p.startsWith("eq.")),
  };
  // Como esta una tira antes de tocarla.
  const START = {
    "lowcut.on": 1, "lowcut.freq": 90, "gate.mode": 3, "gate.threshold": -48, "gate.range": 20,
    "gate.attack": 5, "gate.hold": 100, "gate.release": 200, "gate.filter.freq": 1000,
    "comp.on": 1, "comp.detector": 1, "comp.envelope": 1, "comp.threshold": -20, "comp.ratio": 5,
    "comp.knee": 2, "comp.attack": 10, "comp.hold": 10, "comp.release": 150, "comp.mix": 100,
    "comp.filter.freq": 1000, "eq.on": 1,
    "eq.1.type": 1, "eq.1.freq": 120, "eq.2.type": 2, "eq.2.freq": 450, "eq.2.gain": -2,
    "eq.3.type": 2, "eq.3.freq": 2500, "eq.3.gain": 1.5, "eq.4.type": 4, "eq.4.freq": 8000,
  };
  const values = new Map();
  function read(id, param) {
    const key = `${id}:${param}`;
    if (!values.has(key)) {
      const k = SCALES[param];
      const fallback = param.endsWith(".q") ? 2 : k.min > 0 ? k.min : 0;
      values.set(key, setting(param, START[param] ?? fallback));
    }
    return values.get(key);
  }
  function write(id, param, next) {
    values.set(`${id}:${param}`, next);
    return { ...next };
  }

  // Efectos: que hay en cada procesador, con sus parametros (recorrido 0..1) o
  // la opcion elegida ([n]), y que tiras tienen insert.
  const effects = [0, 10, 13, 31];
  const PARAMS = {
    0: [0.1, 0.6, 0.5, 0.65, 0.6, 0.5, 0.3, 0.75, 0.5, 0.5, 0.4, 0.2],
    1: [0.1, 0.4, 0.45, 0.6, 0.55, 0.5, 0.3, 0.75, 0.3, 0.4],
    10: [1, 0.166, [0], [0], [1], 0.5, 0.2, 0.7, 0.2, 0.3, 0.3, 0.7],
    13: [0.4, 0.5, 0.5, 0.45, 0.45, 0.5, 0.2, 0.85, 0.5, 0.3, 0.5],
  };
  const paramSets = new Map();
  function fxParams(fx) {
    if (!paramSets.has(fx)) {
      const set = PARAMS[effects[fx - 1]] ?? Array(12).fill(0.5);
      paramSets.set(
        fx,
        set.map((v, i) => ({
          param: i + 1,
          value: Array.isArray(v) ? { type: "choice", value: v[0] } : { type: "level", value: v },
        })),
      );
    }
    return paramSets.get(fx);
  }
  const FX_SENDERS = { 1: ["ch2", "ch8"], 2: ["ch3"], 3: ["ch4", "ch6"], 4: [] };
  const inserts = new Map();
  function insert(id) {
    if (!inserts.has(id)) inserts.set(id, { id, slot: 0, on: false });
    return inserts.get(id);
  }

  // Que sale por cada salida, con los indices de la mesa (lib/routes.ts).
  const upTo = (n) => Array.from({ length: n }, (_, i) => i);
  const routes = {
    aux: [26, 27, 28, 29, 30, 31],
    main: [0],
    p16: upTo(16),
    usb: upTo(18),
  };

  // Envios: cuanto manda cada tira a cada escucha (bus) y efecto.
  const sends = new Map();
  function send(kind, id, n) {
    const key = `${kind}:${id}:${n}`;
    if (!sends.has(key)) {
      const named = signal.get(id) !== null;
      const base = kind === "bus" ? 0.45 + (((Number(id.replace(/\D/g, "")) || 1) * 7 + n * 3) % 6) * 0.05 : 0.4;
      // A los efectos manda solo quien los usa (y la voz, a todos).
      const uses =
        kind === "fx"
          ? id === "ch1" || FX_SENDERS[n].includes(id)
          : n !== options.sub || id === "ch5" || id === "ch7";
      const level = named && uses ? base : 0;
      sends.set(key, { id, [kind]: n, level, db: db(level), tap: kind === "bus" ? 3 : 4 });
    }
    return sends.get(key);
  }
  const senders = (fx) =>
    strips.filter((s) => s.id.startsWith("ch") || s.id === "aux" || (!fx && s.id.startsWith("fx")));

  // Lo que comparten los grupos y los canales elegidos: lo hace la app de verdad.
  let groups = [];
  function move(id, delta) {
    const s = find(id);
    const value = Math.min(1, Math.max(0, fromDb((s.db ?? -90) + delta)));
    Object.assign(s, { fader: value, db: db(value) });
    emit("mixer-event", { kind: "fader", id, fader: value, db: s.db });
  }
  function fromDb(d) {
    if (d >= -10) return (d + 30) / 40;
    if (d >= -30) return (d + 50) / 80;
    if (d >= -60) return (d + 70) / 160;
    return (d + 90) / 480;
  }

  // Copiar escuchas y «Más de mí»: lo que en la app hace el nucleo.
  function setSend(id, bus, level) {
    Object.assign(send("bus", id, bus), { level, db: db(level) });
    return { id, level, db: db(level) };
  }
  let server = null;

  const callbacks = new Map();
  const listeners = new Map();
  let nextCallback = 1;
  let blocks = [];
  let tick = 0;

  function emit(event, payload) {
    for (const id of listeners.get(event) ?? []) callbacks.get(id)?.({ event, id, payload });
  }

  // Niveles que se mueven, veinte veces por segundo.
  setInterval(() => {
    tick += 1;
    const levels = {};
    let n = 0;
    for (const s of strips) {
      const base = signal.get(s.id);
      n += 1;
      const wave = Math.sin(tick / 3 + n * 1.7) * 4 + Math.sin(tick / 7 + n) * 3;
      // El bombo suena a golpes.
      const hit = -10 - 40 * Math.min(1, ((tick % 12) / 12) * 1.6);
      const value = base === null || s.muted ? -90 : s.name === "Bombo" ? hit : base + wave;
      const stereo = s.id === "lr" || s.id === "aux" || s.id.startsWith("fx");
      levels[s.id] = stereo ? [value, value - 1.5] : [value];
    }
    if (blocks.includes("strips")) emit("mixer-meters", { block: "strips", levels });
    // Cuanto bajan el gate y el compresor: lo que pase del umbral.
    if (blocks.includes("dynamics")) {
      const reduced = {};
      for (const s of strips.filter((s) => s.id.startsWith("ch"))) {
        const [level] = levels[s.id];
        const over = level - read(s.id, "comp.threshold").value;
        const under = read(s.id, "gate.threshold").value - level;
        reduced[`comp:${s.id}`] = [read(s.id, "comp.on").value && over > 0 ? over * 0.7 : 0];
        reduced[`gate:${s.id}`] = [read(s.id, "gate.on").value && under > 0 ? 20 : 0];
      }
      emit("mixer-meters", { block: "dynamics", levels: reduced });
    }
    // Un espectro inventado de una voz.
    if (blocks.includes("rta")) {
      const rta = Array.from({ length: 100 }, (_, i) => {
        const hill = (at, width, height) => height * Math.exp(-(((i - at) / width) ** 2));
        const wave = Math.sin(tick / 4 + i / 3) * 3 + Math.sin(tick / 9 + i / 7) * 3;
        return -75 + hill(32, 10, 45) + hill(55, 12, 32) + hill(72, 9, 20) + wave;
      });
      emit("mixer-meters", { block: "rta", levels: { rta } });
    }
  }, 50);

  const commands = {
    discover_mixers: () => (options.found ? [MIXER] : []),
    find_mixer: ({ ip }) => (ip === MIXER.ip ? MIXER : null),
    connect_mixer: () => null,
    disconnect_mixer: () => null,
    get_strips: () => structuredClone(strips),
    set_fader: ({ id, value }) => {
      const s = find(id);
      const delta = (db(value) ?? -90) - (s.db ?? -90);
      Object.assign(s, { fader: value, db: db(value) });
      for (const g of groups.filter((g) => g.linked.includes("fader") && g.members.includes(id))) {
        for (const other of g.members) if (other !== id) move(other, delta);
      }
      return db(value);
    },
    toggle_mute: ({ id }) => {
      const s = find(id);
      s.muted = !s.muted;
      return s.muted;
    },
    set_solo: ({ id, on }) => void (find(id).solo = on),
    clear_solos: () => void strips.forEach((s) => s.solo !== null && (s.solo = false)),
    set_pan: ({ id, value }) => void (find(id).pan = value),
    set_name: ({ id, name }) => void (find(id).name = name),
    set_color: ({ id, color }) => void (find(id).color = color),
    set_gain: ({ id, db: gain }) => {
      find(id).gain = Math.round(gain * 2) / 2;
      return { db: find(id).gain, short: false };
    },
    set_phantom: ({ id, on }) => void (find(id).phantom = on),
    set_groups: (args) => void (groups = args.groups),
    move_group: ({ ids, from, to }) => {
      for (const id of ids) move(id, (db(to) ?? -90) - (db(from) ?? -90));
      return db(to);
    },
    set_group_mute: ({ ids, muted }) => {
      for (const id of ids) {
        find(id).muted = muted;
        emit("mixer-event", { kind: "mute", id, muted });
      }
    },
    set_group_solo: ({ ids, on }) => void ids.forEach((id) => (find(id).solo = on)),
    get_params: ({ id, block }) => (BLOCKS[block] ?? []).map((p) => ({ ...read(id, p) })),
    set_param: ({ id, param, value }) => write(id, param, setting(param, value)),
    set_param_position: ({ id, param, position }) => {
      const k = SCALES[param];
      const value = k.from ? k.from * (k.to / k.from) ** position : k.min + (k.max - k.min) * position;
      return write(id, param, setting(param, value));
    },
    set_analyzer: () => null,
    get_channel_sends: ({ id }) => [1, 2, 3, 4, 5, 6].map((n) => ({ ...send("bus", id, n) })),
    get_channel_fx_sends: ({ id }) => [1, 2, 3, 4].map((n) => ({ ...send("fx", id, n) })),
    get_bus_sends: ({ bus }) => senders(false).map((s) => ({ ...send("bus", s.id, bus) })),
    get_fx_sends: ({ fx }) => senders(true).map((s) => ({ ...send("fx", s.id, fx) })),
    set_send_level: ({ id, bus, value }) => {
      Object.assign(send("bus", id, bus), { level: value, db: db(value) });
      return db(value);
    },
    set_fx_send_level: ({ id, fx, value }) => {
      Object.assign(send("fx", id, fx), { level: value, db: db(value) });
      return db(value);
    },
    get_inserts: () =>
      strips.filter((s) => /^(ch|bus|lr)/.test(s.id)).map((s) => ({ ...insert(s.id) })),
    set_insert_slot: ({ id, slot }) => void (insert(id).slot = slot),
    set_insert_on: ({ id, on }) => void (insert(id).on = on),
    get_effects: () => effects.map((effect, i) => ({ fx: i + 1, effect })),
    set_effect: ({ fx, effect }) => {
      effects[fx - 1] = effect;
      paramSets.delete(fx);
    },
    get_effect_params: ({ fx }) => structuredClone(fxParams(fx)),
    set_effect_param: ({ fx, param, value }) => void (fxParams(fx)[param - 1].value = value),
    get_routes: ({ kind }) => routes[kind].map((source, i) => ({ output: kind, number: i + 1, source })),
    set_route: ({ kind, number, source }) => {
      routes[kind][number - 1] = source;
      return { output: kind, number, source };
    },
    set_stereo_link: ({ id, linked }) => {
      const first = strips.findIndex((s) => s.id === id);
      for (const s of strips.slice(first, first + 2)) s.linked = linked;
    },
    watch_meters: (args) => void (blocks = args.blocks),
    get_current_snapshot: () => ({ number: 1, name: "Ensayo" }),
    get_snapshots: () => [{ number: 1, name: "Ensayo" }],
    set_send_tap: ({ id, bus, tap }) => void (send("bus", id, bus).tap = tap),
    set_fx_send_tap: ({ id, fx, tap }) => void (send("fx", id, fx).tap = tap),
    copy_mix: ({ from, to, mute }) => {
      for (const bus of to) {
        if (mute) {
          find(`bus${bus}`).muted = true;
          emit("mixer-event", { kind: "mute", id: `bus${bus}`, muted: true });
        }
        for (const s of senders(false)) {
          setSend(s.id, bus, from === null ? s.fader : send("bus", s.id, from).level);
        }
      }
    },
    reset_mix: ({ buses }) => {
      for (const bus of buses) for (const s of senders(false)) setSend(s.id, bus, 0);
    },
    more_of_me: ({ bus, ids, up }) => {
      const sent = [];
      for (const s of senders(false)) {
        const { level } = send("bus", s.id, bus);
        if (level === 0) continue;
        const step = ids.includes(s.id) ? 2 : -1;
        sent.push(setSend(s.id, bus, fromDb(db(level) + step * (up ? 1 : -1))));
      }
      return { sends: sent, atCeiling: false };
    },
    server_start: () =>
      (server = {
        port: 8080,
        addresses: ["192.168.1.20"],
        invites: [1, 2, 3, 4, 5, 6].map((bus) => ({ bus, token: `ejemplo${bus}` })),
        devices: [],
        notices: [],
      }),
    server_stop: () => void (server = null),
    server_status: () => server && structuredClone(server),
    musician_own: () => null,
    server_qr: () => '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"></svg>',
    set_links: () => null,
    check_update: () => ({ current: "0.3.0", enabled: true, available: null }),
    read_copy: () => "{}",
    save_auto_copy: () => false,
  };

  window.__TAURI_INTERNALS__ = {
    transformCallback(callback) {
      const id = nextCallback++;
      callbacks.set(id, callback);
      return id;
    },
    unregisterCallback: (id) => callbacks.delete(id),
    async invoke(cmd, args = {}) {
      if (cmd === "plugin:event|listen") {
        listeners.set(args.event, [...(listeners.get(args.event) ?? []), args.handler]);
        return args.handler;
      }
      if (cmd.startsWith("plugin:")) return null;
      const command = commands[cmd];
      if (!command) {
        console.warn(`mesa simulada: falta la orden ${cmd}`);
        throw new Error(`falta la orden ${cmd}`);
      }
      return command(args) ?? null;
    },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
})();
