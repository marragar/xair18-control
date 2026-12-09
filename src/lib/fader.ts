// Formato para mostrar. La curva real vive en el dominio Rust
// (crates/domain/src/fader.rs); el backend ya manda los dB calculados.

export function formatDb(db: number | null): string {
  if (db === null) return "-∞";
  const rounded = Math.round(db * 10) / 10;
  return `${rounded > 0 ? "+" : ""}${rounded.toFixed(1)}`;
}
