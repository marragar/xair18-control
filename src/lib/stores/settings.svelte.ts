// Ajustes de la app, guardados en el dispositivo (specs 019 y 070).

export interface Settings {
  /** Identificadores de las tiras de "Mi capa" (spec 019). */
  myLayer: string[];
}

export const DEFAULT_SETTINGS: Settings = {
  myLayer: [],
};

const KEY = "xair-control.settings";

/** Lo guardado puede ser de otra version o estar roto: solo se toma lo que encaja. */
function load(): Settings {
  const out: Settings = structuredClone(DEFAULT_SETTINGS);
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    if (typeof saved !== "object" || saved === null) return out;
    for (const key of Object.keys(out) as (keyof Settings)[]) {
      const value = (saved as Record<string, unknown>)[key];
      const sameKind = typeof value === typeof out[key] && Array.isArray(value) === Array.isArray(out[key]);
      if (sameKind) Object.assign(out, { [key]: value });
    }
  } catch {
    // Sin almacenamiento o con datos ilegibles: valores por defecto.
  }
  return out;
}

class SettingsStore {
  values = $state<Settings>(load());

  set<K extends keyof Settings>(key: K, value: Settings[K]): void {
    this.values[key] = value;
    try {
      localStorage.setItem(KEY, JSON.stringify(this.values));
    } catch {
      // Si no se puede guardar, el ajuste vale hasta cerrar la app.
    }
  }
}

export const settings = new SettingsStore();
