// Atajos de teclado (spec 072): que acciones hay y como se escribe una
// combinacion de teclas. Que hace cada una, en stores/keyboard.svelte.ts.

export const SHORTCUT_GROUPS = [
  {
    title: "Tira elegida",
    actions: [
      { id: "previous", label: "Canal anterior", key: "ArrowLeft" },
      { id: "next", label: "Canal siguiente", key: "ArrowRight" },
      { id: "faderUp", label: "Subir el fader", key: "ArrowUp" },
      { id: "faderDown", label: "Bajar el fader", key: "ArrowDown" },
      { id: "mute", label: "Mute", key: "M" },
      { id: "solo", label: "Solo", key: "S" },
    ],
  },
  {
    title: "Mezcla",
    actions: [
      { id: "undo", label: "Deshacer", key: "Ctrl+Z" },
      { id: "clearSolos", label: "Quitar solos", key: "Shift+S" },
      { id: "layer", label: "Siguiente capa", key: "L" },
    ],
  },
  {
    title: "Ir a",
    actions: [
      { id: "goMix", label: "Mezcla", key: "1" },
      { id: "goChannel", label: "Canal", key: "2" },
      { id: "goMonitors", label: "Escuchas", key: "3" },
      { id: "goMeters", label: "Niveles", key: "4" },
      { id: "goSettings", label: "Ajustes", key: "5" },
    ],
  },
] as const;

export type ActionId = (typeof SHORTCUT_GROUPS)[number]["actions"][number]["id"];

/** Combinacion por accion; "" = sin tecla. */
export type Shortcuts = Record<ActionId, string>;

const ACTIONS = SHORTCUT_GROUPS.flatMap((group) => [...group.actions]);

export const DEFAULT_SHORTCUTS = Object.fromEntries(
  ACTIONS.map((action) => [action.id, action.key]),
) as Shortcuts;

export function actionLabel(id: ActionId): string {
  return ACTIONS.find((action) => action.id === id)?.label ?? id;
}

/** Sirven para moverse por la pantalla o no son una tecla por si solas. */
const NOT_ALLOWED = new Set(
  "Enter, ,Tab,Escape,Shift,Control,Alt,AltGraph,Meta,CapsLock,NumLock,Dead,Unidentified,Process".split(
    ",",
  ),
);

/** "M", "Shift+S", "Ctrl+Z", "ArrowUp"... null si no vale como atajo. */
export function shortcutOf(e: KeyboardEvent): string | null {
  if (NOT_ALLOWED.has(e.key) || e.metaKey) return null;
  const single = [...e.key].length === 1;
  const key = single ? e.key.toUpperCase() : e.key;
  // En "?" las mayusculas ya van en el simbolo. Con AltGr, Windows dice Ctrl+Alt.
  const shift = e.shiftKey && (!single || key !== e.key.toLowerCase());
  const plain = e.getModifierState("AltGraph");
  return [
    e.ctrlKey && !plain ? "Ctrl+" : "",
    e.altKey && !plain ? "Alt+" : "",
    shift ? "Shift+" : "",
    key,
  ].join("");
}

const NAMES: Record<string, string> = {
  ArrowLeft: "←",
  ArrowRight: "→",
  ArrowUp: "↑",
  ArrowDown: "↓",
  Shift: "Mayús",
  Delete: "Supr",
  Backspace: "Retroceso",
  Insert: "Insert",
  Home: "Inicio",
  End: "Fin",
  PageUp: "Re Pág",
  PageDown: "Av Pág",
};

/** Como se ensena: "Mayús + S". */
export function shortcutText(shortcut: string): string {
  // La propia tecla puede ser "+".
  const parts = shortcut.split(/(?<=.)\+(?=.)/);
  return parts.map((part) => NAMES[part] ?? part).join(" + ");
}
