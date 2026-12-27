// Antes que la mesa simulada: `?phone` abre la escucha de un musico; sin nada, la app.
export const isPhone = location.search === "?phone";
window.__deskOptions = isPhone ? { phone: {} } : { found: true, mix: true };
if (isPhone && !location.hash) {
  history.replaceState(null, "", `${location.pathname}${location.search}#k=ejemplo1`);
}
