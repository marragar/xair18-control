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
    "automix.on": onOff, "automix.group": choice(3), "automix.weight": lin(-12, 12, 0.5),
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
  const blockParams = (id, block) => {
    if (block === "automix") return id === "lr" ? ["automix.on"] : ["automix.group", "automix.weight"];
    return BLOCKS[block] ?? [];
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
  // Servir las escuchas (specs 076 y 077): quien ha entrado y sus avisos.
  let server = null;
  let lastId = 0;
  const invites = [1, 2, 3, 4, 5, 6].map((bus) => ({ bus, token: `ejemplo${bus}` }));
  const renew = (bus) => (invites[bus - 1].token = `ejemplo${bus}-${++lastId}`);
  const device = (id) => server.devices.find((d) => d.id === id);

  // Un dibujo con pinta de codigo QR: no lleva a ningun sitio.
  function fakeQr(text) {
    const N = 29;
    let seed = [...text].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7);
    const bit = () => ((seed = (seed * 1103515245 + 12345) >>> 0) >>> 16) & 1;
    let path = "";
    for (let y = 0; y < N; y += 1) {
      for (let x = 0; x < N; x += 1) {
        const corner = [[0, 0], [N - 7, 0], [0, N - 7]].find(
          ([cx, cy]) => x >= cx - 1 && x <= cx + 7 && y >= cy - 1 && y <= cy + 7,
        );
        let dark = bit() === 1;
        if (corner) {
          const d = Math.max(Math.abs(x - corner[0] - 3), Math.abs(y - corner[1] - 3));
          dark = d === 3 || d <= 1;
        }
        if (dark) path += `M${x} ${y}h1v1h-1z`;
      }
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-2 -2 ${N + 4} ${N + 4}"><path d="${path}"/></svg>`;
  }

  // El movil de un musico: sin Tauri, habla con el ordenador por WebSocket.
  let phoneSocket = null;
  const phone = options.phone && {
    bus: 1, master: true, ceiling: 0, paused: false, own: ["ch1"],
    token: "propio", notice: null, locked: false, ...options.phone,
  };
  const PHONE_COMMANDS = {
    get_strips: () => structuredClone(strips),
    get_bus_sends: () => commands.get_bus_sends({ bus: phone.bus }),
    set_send_level: ({ id, value }) => {
      const top = fromDb(phone.ceiling ?? 10);
      return setSend(id, phone.bus, Math.min(value, top));
    },
    set_fader: (args) => commands.set_fader(args),
    toggle_mute: (args) => commands.toggle_mute(args),
    more_of_me: ({ up }) => commands.more_of_me({ bus: phone.bus, ids: phone.own, up }),
    notify: ({ kind }) => {
      phone.notice = kind;
      phoneSocket.deliver({ hello: { ...phone } });
    },
  };

  if (options.phone) {
    const Real = window.WebSocket;
    window.WebSocket = class {
      static OPEN = 1;
      constructor(url, protocols) {
        // La conexion de Vite sigue siendo de verdad.
        if (!String(url).endsWith("/ws")) return new Real(url, protocols);
        this.readyState = 1;
        phoneSocket = this;
        setTimeout(() => this.onopen?.(), 0);
      }
      deliver(message) {
        setTimeout(() => this.onmessage?.({ data: JSON.stringify(message) }), 0);
      }
      send(text) {
        const { token, seq, cmd, args } = JSON.parse(text);
        if (token !== undefined) return this.deliver({ hello: { ...phone } });
        const command = PHONE_COMMANDS[cmd];
        if (!command) {
          console.warn(`movil simulado: falta la orden ${cmd}`);
          return this.deliver({ seq, error: "no permitido" });
        }
        this.deliver({ seq, ok: command(args ?? {}) ?? null });
      }
      close() {
        this.readyState = 3;
      }
    };
  }

  // Escenas de la mesa, lo que recupera cada una y las copias en el equipo.
  const scenes = Array.from({ length: 64 }, (_, i) => ({ number: i + 1, name: "" }));
  ["Ensayo", "Bolo: rock", "Baladas", "Acústico", "Descanso"].forEach((n, i) => (scenes[i].name = n));
  let currentScene = 1;
  const SCOPE = ["faders", "mutes", "sends", "monitors", "eq", "dynamics", "effects",
    "routing", "preamp", "config"];
  const scopes = new Map();
  function scope(number) {
    if (!scopes.has(number)) scopes.set(number, new Set(SCOPE));
    const on = scopes.get(number);
    return { items: SCOPE.map((id) => ({ id, state: on.has(id) ? "on" : "off" })), hidden: false };
  }
  const PRESETS = {
    all: SCOPE,
    keepmonitors: SCOPE.filter((id) => !["sends", "monitors", "routing", "preamp"].includes(id)),
    levels: ["faders", "mutes"],
  };

  const NOW = Date.now();
  const ago = (minutes) => NOW - minutes * 60_000;
  const copies = {
    folder: "Documentos/xair-control",
    files: [{ name: "Antes del bolo", modified: ago(95) }],
    auto: [4, 19, 34].map((m) => ({ name: `auto-${m}`, modified: ago(m) })),
  };
  const journal = [
    { at: ago(1), author: "app", what: "fader", id: "ch1" },
    { at: ago(2), author: "phone", phone: 4, what: "send", id: "ch7", number: 4 },
    { at: ago(4), author: "other", what: "mute", id: "ch3" },
    { at: ago(9), author: "app", what: "sceneload", number: 2 },
    { at: ago(12), author: "app", what: "eq", id: "ch1" },
  ];
  let differences = [
    { id: "ch1", control: "fader", bus: null, before: 0, now: 3 },
    { id: "ch1", control: "send", bus: 1, before: -12, now: -6 },
    { id: "ch3", control: "muted", bus: null, before: false, now: true },
    { id: "ch5", control: "comp.threshold", bus: null, before: -20, now: -28 },
  ];

  // Acoples, ecualizador del principal y analizador.
  let listening = null;
  const cut = new Set();
  let analyzer = "ch1";
  let masterEq = { on: false, mode: 0, gains: Array(31).fill(0) };
  const BANDS = [20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630,
    800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000];
  let surround = { x: 0.5, front: 0.8 };

  // `live`: un canal que roza el maximo, otro sin senal y otro en mute que suena.
  if (options.live) {
    signal.set("ch1", -5);
    signal.set("ch5", -70);
    find("ch2").muted = true;
  }

  function runStep(step) {
    const s = find(step.id);
    if (step.kind === "mute") {
      const before = { kind: "mute", id: step.id, muted: s.muted };
      s.muted = step.muted;
      emit("mixer-event", { kind: "mute", id: step.id, muted: s.muted });
      return { before, after: step };
    }
    if (step.kind === "fader" || step.kind === "fader_by") {
      const before = { kind: "fader", id: step.id, db: s.db };
      const target = step.kind === "fader" ? step.db : (s.db ?? -90) + step.db;
      move(step.id, target - (s.db ?? -90));
      return { before, after: { kind: "fader", id: step.id, db: s.db } };
    }
    const now = send("bus", step.id, step.bus);
    const before = { kind: "send", id: step.id, bus: step.bus, db: now.db };
    const target = step.kind === "send" ? step.db : (now.db ?? -90) + step.db;
    setSend(step.id, step.bus, fromDb(target));
    return { before, after: { kind: "send", id: step.id, bus: step.bus, db: target } };
  }

  const callbacks = new Map();
  const listeners = new Map();
  let nextCallback = 1;
  let blocks = [];
  let tick = 0;

  function emit(event, payload) {
    if (event === "mixer-event") phoneSocket?.deliver({ event: payload });
    for (const id of listeners.get(event) ?? []) callbacks.get(id)?.({ event, id, payload });
  }

  // `mix`: los medidores siguen a faders, mutes, envios y ganancia, para la web
  // (spec 188). En la mesa de verdad los de canal son antes del fader.
  const sum = (dbs) => 10 * Math.log10(dbs.reduce((total, d) => total + 10 ** (d / 10), 1e-9));
  function mixed(s, raw, levels, inputs) {
    const sources = strips.filter((o) => /^(ch|aux|fx)/.test(o.id));
    let level = raw;
    if (s.id.startsWith("fx") && raw > -90) {
      // El efecto devuelve lo que le mandan: sin canales, se calla.
      const fx = Number(s.id.slice(2));
      const fed = sources.filter((o) => o.id.startsWith("ch"));
      level = sum(fed.map((o) => levels[o.id][0] + (send("fx", o.id, fx).db ?? -90)));
    }
    if (s.id === "lr") level = sum(sources.map((o) => levels[o.id][0]));
    else if (s.id.startsWith("bus")) {
      const bus = Number(s.id.slice(3));
      const heard = sources.filter((o) => !o.muted);
      const before = (o) => (o.id.startsWith("fx") ? levels[o.id][0] : inputs[o.id]);
      level = sum(heard.map((o) => before(o) + (send("bus", o.id, bus).db ?? -90)));
    }
    return s.muted ? -90 : Math.max(-90, Math.min(0, level + (s.db ?? -90)));
  }
  /** Los otros puntos de medida de «Niveles». */
  function emitPoints(levels, inputs) {
    if (blocks.includes("inputs")) {
      const points = { inaux: [inputs.aux, inputs.aux] };
      for (let i = 1; i <= 16; i += 1) points[`in${i}`] = [inputs[`ch${i}`]];
      emit("mixer-meters", { block: "inputs", levels: points });
    }
    if (blocks.includes("outputs")) {
      const points = { mainout: levels.lr, phones: levels.lr };
      for (let i = 1; i <= 6; i += 1) points[`auxout${i}`] = levels[`bus${i}`];
      emit("mixer-meters", { block: "outputs", levels: points });
    }
  }

  // Niveles que se mueven, veinte veces por segundo.
  let dropped = false;
  setInterval(() => {
    // La mesa apagada o fuera de la red: no llega nada.
    if (dropped) return;
    tick += 1;
    const levels = {};
    const inputs = {};
    let n = 0;
    for (const s of strips) {
      const base = signal.get(s.id);
      n += 1;
      const wave = Math.sin(tick / 3 + n * 1.7) * 4 + Math.sin(tick / 7 + n) * 3;
      // El bombo suena a golpes.
      const hit = -10 - 40 * Math.min(1, ((tick % 12) / 12) * 1.6);
      const silent = base === null || (s.muted && !options.live);
      let value = silent ? -90 : s.name === "Bombo" ? hit : Math.min(0, base + wave);
      if (options.mix) {
        const raw = base === null ? -90 : (s.name === "Bombo" ? hit : base + wave) + (s.gain ?? 24) - 24;
        inputs[s.id] = Math.min(0, raw);
        value = mixed(s, raw, levels, inputs);
      }
      const stereo = s.id === "lr" || s.id === "aux" || s.id.startsWith("fx");
      levels[s.id] = stereo ? [value, value - 1.5] : [value];
    }
    if (blocks.includes("strips")) emit("mixer-meters", { block: "strips", levels });
    if (options.mix) emitPoints(levels, inputs);
    // Cuanto bajan el gate y el compresor: lo que pase del umbral.
    if (blocks.includes("dynamics")) {
      const reduced = {};
      for (const s of strips.filter((s) => s.id.startsWith("ch"))) {
        const level = options.mix ? inputs[s.id] : levels[s.id][0];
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
        // El bombo y el bajo se pisan en los graves; lo demas parece una voz.
        if (analyzer === "ch7") return -75 + hill(18, 6, 50) + hill(55, 8, 22) + wave;
        if (analyzer === "ch5") return -75 + hill(21, 7, 46) + hill(42, 9, 28) + wave;
        return -75 + hill(32, 10, 45) + hill(55, 12, 32) + hill(72, 9, 20) + wave;
      });
      emit("mixer-meters", { block: "rta", levels: { rta } });
    }
    // El monitor de la voz se acopla a 2,5 kHz hasta que se corta.
    if (listening && tick % 4 === 0) {
      const howling = listening === "bus1" && !cut.has(listening);
      const howls = howling ? [{ hz: 2500, db: -14, growing: true, urgent: true }] : [];
      emit("feedback", { id: listening, howls });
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
    set_gain: ({ id, db: gain, assist }) => {
      // GainAssist: el fader se mueve al reves lo mismo que la ganancia.
      if (assist) move(id, find(id).gain - gain);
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
    get_params: ({ id, block }) => blockParams(id, block).map((p) => ({ ...read(id, p) })),
    set_param: ({ id, param, value }) => write(id, param, setting(param, value)),
    set_param_position: ({ id, param, position }) => {
      const k = SCALES[param];
      const value = k.from ? k.from * (k.to / k.from) ** position : k.min + (k.max - k.min) * position;
      return write(id, param, setting(param, value));
    },
    set_analyzer: ({ id }) => void (analyzer = id),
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
    get_current_snapshot: () => ({ ...scenes[currentScene - 1] }),
    get_snapshots: () => structuredClone(scenes),
    load_snapshot: ({ number }) => void (currentScene = number),
    save_snapshot: ({ number, name }) => {
      currentScene = number;
      return (scenes[number - 1].name = name);
    },
    rename_snapshot: ({ number, name }) => (scenes[number - 1].name = name),
    delete_snapshot: ({ number }) => (scenes[number - 1].name = ""),
    get_recall_scope: ({ number }) => scope(number),
    set_recall_scope: ({ number, item, on }) => {
      scope(number);
      scopes.get(number)[on ? "add" : "delete"](item);
      return { confirmed: true, scope: scope(number) };
    },
    apply_scope_preset: ({ number, preset }) => {
      scopes.set(number, new Set(PRESETS[preset]));
      return { confirmed: true, scope: scope(number) };
    },
    list_copies: () => structuredClone(copies),
    save_copy: ({ name }) => {
      copies.files.unshift({ name, modified: Date.now() });
      return 0;
    },
    open_copy: () => "{}",
    check_copy: () => ({ strips: strips.length, effects: true, routes: true, phantom: ["ch12"] }),
    apply_copy: () => ({ changed: 14, failed: 0 }),
    get_journal: () => structuredClone(journal),
    remember_desk: () => 0,
    get_differences: () => structuredClone(differences),
    restore_strips: ({ ids }) => {
      differences = differences.filter((d) => !ids.includes(d.id));
      return { changed: ids.length, failed: 0 };
    },
    listen_feedback: ({ id }) => void (listening = id),
    cut_feedback: ({ id, hz }) => {
      cut.add(id);
      return { kind: "done", id, param: "eq.3.gain", hz, before: 0, after: -3 };
    },
    restore_cut: ({ id }) => void cut.delete(id),
    advise_gains: ({ readings }) =>
      readings.map(({ id, peak }) => {
        const delta = Math.max(-12, Math.min(12, Math.round(-12 - peak)));
        const kind = peak < -50 ? "silent" : Math.abs(delta) < 2 ? "fine" : "change";
        return { id, kind, delta };
      }),
    get_master_eq: () => structuredClone(masterEq),
    switch_master_eq: ({ on }) => void (masterEq.on = on),
    set_master_eq: ({ eq }) => void (masterEq = eq),
    propose_room_eq: () => {
      // Una sala con bastante grave alrededor de 125 Hz y algo de dureza en 3 kHz.
      const hill = (i, at, width, height) => height * Math.exp(-(((i - at) / width) ** 2));
      const response = BANDS.map((hz, i) =>
        hz < 40 || hz > 16000 ? null : hill(i, 8, 2.5, 8) + hill(i, 22, 2, 5) - hill(i, 16, 3, 2),
      );
      const gains = response.map((v) => Math.max(-9, Math.min(3, -Math.round((v ?? 0) * 2) / 2)));
      return { hz: BANDS, gains, response };
    },
    get_surround: ({ front, rear }) => ({
      ...surround,
      levelDb: -6,
      frontLinked: find(`bus${front}`).linked,
      rearLinked: find(`bus${rear}`).linked,
    }),
    place_surround: ({ id, front, rear, x, depth }) => {
      surround = { x, front: depth };
      const levels = [[front, depth * (1 - x)], [front + 1, depth * x],
        [rear, (1 - depth) * (1 - x)], [rear + 1, (1 - depth) * x]];
      return levels.map(([bus, part]) => ({ bus, ...setSend(id, bus, part * 0.75) }));
    },
    run_steps: ({ steps }) => ({ done: steps.map(runStep), failed: null }),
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
      (server = { port: 8080, addresses: ["192.168.1.20"], invites, devices: [], notices: [] }),
    server_stop: () => void (server = null),
    server_status: () => server && structuredClone(server),
    server_qr: ({ text }) => fakeQr(text),
    musician_own: () => null,
    musician_rules: ({ id, master, ceiling }) => void Object.assign(device(id), { master, ceiling }),
    musician_pause: ({ id, paused }) => {
      device(id).paused = paused;
      if (paused) renew(device(id).bus);
    },
    musician_remove: ({ id }) => {
      renew(device(id).bus);
      server.devices = server.devices.filter((d) => d.id !== id);
    },
    musician_forget_all: () => {
      for (const { bus } of invites) renew(bus);
      Object.assign(server, { devices: [], notices: [] });
    },
    notice_seen: ({ id }) => void (server.notices = server.notices.filter((n) => n.id !== id)),
    set_links: () => null,
    check_update: () => ({ current: "0.3.0", enabled: true, available: null }),
    read_copy: () => "{}",
    save_auto_copy: () => false,
  };

  // Para que un tema haga que pasen cosas: un corte, un movil que entra o avisa.
  window.__desk = {
    drop(on) {
      dropped = on;
    },
    /** Lo que llega a una tira; null = nada. */
    signal(id, level) {
      signal.set(id, level);
    },
    join(bus, kind = "phone") {
      server.devices.push({
        id: ++lastId, bus, kind, connected: true, paused: false,
        master: true, ceiling: 0, joined: Date.now(),
      });
      emit("musicians-changed", null);
    },
    notice(bus, kind) {
      server.notices.push({ id: ++lastId, bus, kind, at: Date.now() });
      emit("musicians-changed", null);
    },
  };

  if (options.phone) return;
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
