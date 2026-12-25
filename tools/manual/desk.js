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
      solo: false,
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
    ...BUSES.map((name, i) => strip(`bus${i + 1}`, name, 6, 0.72, -18, { solo: false })),
    strip("lr", "", 7, 0.75, -10, { solo: null }),
  ];
  const find = (id) => strips.find((s) => s.id === id);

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
    if (!blocks.includes("strips")) return;
    const levels = {};
    let n = 0;
    for (const s of strips) {
      const base = signal.get(s.id);
      n += 1;
      const wave = Math.sin(tick / 3 + n * 1.7) * 4 + Math.sin(tick / 7 + n) * 3;
      const value = base === null || s.muted ? -90 : base + wave;
      const stereo = s.id === "lr" || s.id === "aux" || s.id.startsWith("fx");
      levels[s.id] = stereo ? [value, value - 1.5] : [value];
    }
    emit("mixer-meters", { block: "strips", levels });
  }, 50);

  const commands = {
    discover_mixers: () => (options.found ? [MIXER] : []),
    find_mixer: ({ ip }) => (ip === MIXER.ip ? MIXER : null),
    connect_mixer: () => null,
    disconnect_mixer: () => null,
    get_strips: () => structuredClone(strips),
    set_fader: ({ id, value }) => {
      Object.assign(find(id), { fader: value, db: db(value) });
      return db(value);
    },
    toggle_mute: ({ id }) => {
      const s = find(id);
      s.muted = !s.muted;
      return s.muted;
    },
    set_solo: ({ id, on }) => void (find(id).solo = on),
    set_pan: ({ id, value }) => void (find(id).pan = value),
    watch_meters: (args) => void (blocks = args.blocks),
    get_current_snapshot: () => ({ number: 1, name: "Ensayo" }),
    get_snapshots: () => [{ number: 1, name: "Ensayo" }],
    get_params: () => [],
    server_status: () => null,
    set_links: () => null,
    set_groups: () => null,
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
