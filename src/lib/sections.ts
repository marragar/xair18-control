// Secciones de la app (spec 067). Los iconos son trazos SVG en 24 x 24.

export type SectionId =
  | "mix"
  | "channel"
  | "monitors"
  | "musicians"
  | "effects"
  | "meters"
  | "scenes"
  | "routing"
  | "tools"
  | "settings"
  | "more";

export interface Section {
  title: string;
  icon: string;
  /** Frase que se ve en "Mas". */
  summary?: string;
}

export const SECTIONS: Record<SectionId, Section> = {
  mix: { title: "Mezcla", icon: "M5 3v18M12 3v18M19 3v18M2.5 9h5M9.5 15h5M16.5 7h5" },
  channel: { title: "Canal", icon: "M2 16c4 0 4-9 8-9s4 11 7 11 3-5 5-5" },
  monitors: {
    title: "Escuchas",
    icon: "M4 15v-3a8 8 0 0 1 16 0v3M4 14h3v6H4zM17 14h3v6h-3z",
  },
  musicians: {
    title: "Músicos",
    icon: "M8 2.5h8v19H8zM11 18.5h2",
    summary: "Da a cada músico su escucha en su móvil",
  },
  effects: {
    title: "Efectos",
    icon: "M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M18 6l-2.5 2.5M8.5 15.5 6 18",
    summary: "Los 4 procesadores y sus parámetros",
  },
  meters: {
    title: "Niveles",
    icon: "M4 21V11M9 21V5M14 21v-8M19 21V8",
    summary: "Todas las entradas y salidas de un vistazo",
  },
  scenes: { title: "Escenas", icon: "M4 4h16v6H4zM4 14h16v6H4z" },
  routing: {
    title: "Routing",
    icon: "M3 6h6l6 12h6M3 18h6l2-4M13 10l2-4h6",
    summary: "De dónde entra y a dónde sale cada señal",
  },
  tools: {
    title: "Herramientas",
    icon: "M14 7a4 4 0 0 1 5-4l-2 3 1 2 3 0a4 4 0 0 1-6 3L7 20l-3-3 9-8z",
    summary: "Lista del concierto, tempo, copiar escuchas y más",
  },
  settings: {
    title: "Ajustes",
    icon: "M4 7h9M17 7h3M4 17h3M11 17h9M13 4.5v5M7 14.5v5",
    summary: "Aspecto, faders, seguridad y tu capa",
  },
  more: { title: "Más", icon: "M4 6h16M4 12h16M4 18h16" },
};

/** Menu lateral, en pantallas anchas. */
export const SIDEBAR_SECTIONS: SectionId[] = [
  "mix",
  "channel",
  "monitors",
  "musicians",
  "effects",
  "meters",
  "scenes",
  "routing",
  "tools",
  "settings",
];

/** Barra inferior, en pantallas estrechas. */
export const BOTTOM_SECTIONS: SectionId[] = ["mix", "channel", "monitors", "scenes", "more"];

/** Lo que no cabe en la barra inferior. */
export const MORE_SECTIONS: SectionId[] = SIDEBAR_SECTIONS.filter(
  (id) => !BOTTOM_SECTIONS.includes(id),
);
