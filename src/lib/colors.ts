// Los 16 colores de tira de la mesa (spec 012): 8 tonos y sus invertidos. Los
// tonos son variables de app.css. El orden esta sin confirmar con la mesa (ver
// docs/knowledge/protocol/channel-processing.md).

const NAMES = ["Apagado", "Rojo", "Verde", "Amarillo", "Azul", "Magenta", "Cian", "Blanco"];

export interface StripColor {
  index: number;
  hue: string;
  inverted: boolean;
  label: string;
}

export const STRIP_COLORS: StripColor[] = Array.from({ length: 16 }, (_, index) => {
  const tone = index % 8;
  const inverted = index >= 8;
  return {
    index,
    hue: `var(--ch${tone})`,
    inverted,
    label: inverted ? `${NAMES[tone]} invertido` : NAMES[tone],
  };
});
