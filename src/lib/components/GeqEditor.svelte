<script lang="ts">
  // Spec 026: ecualizador grafico de un bus o del principal. Cada banda se mueve
  // desde donde esta, asi que un toque suelto no cambia nada.
  import { onDestroy } from "svelte";
  import { GEQ_LABELS } from "../eq";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";

  let { id }: { id: string } = $props();

  const STEP = 0.5;
  const BIG_STEP = 3;
  const THRESHOLD = 4;
  const DOUBLE_TAP_MS = 350;

  let drag: {
    pointer: number;
    param: string;
    y: number;
    position: number;
    height: number;
    moved: boolean;
  } | null = null;
  let lastTap: { param: string; at: number } | null = null;

  function text(db: number): string {
    return db > 0 ? `+${db}` : String(db);
  }

  const bands = $derived(
    GEQ_LABELS.map((hz, index) => {
      const param = `geq.${index + 1}`;
      const setting = params.get(id, param);
      // Desde la posicion: al arrastrar es la que va al dia.
      const db = setting
        ? Math.round((setting.min + (setting.max - setting.min) * setting.position) / STEP) * STEP
        : null;
      return { hz, param, setting, db };
    }),
  );

  function start(e: PointerEvent & { currentTarget: HTMLElement }, param: string): void {
    const setting = params.get(id, param);
    if (!setting || settings.values.concert || e.button !== 0 || drag) return;
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    e.currentTarget.focus({ preventScroll: true });
    drag = {
      pointer: e.pointerId,
      param,
      y: e.clientY,
      position: setting.position,
      height: e.currentTarget.clientHeight,
      moved: false,
    };
    params.drag(id, param, true);
  }

  function move(e: PointerEvent): void {
    if (drag?.pointer !== e.pointerId) return;
    if (!drag.moved) {
      if (Math.abs(e.clientY - drag.y) < THRESHOLD) return;
      drag.moved = true;
      drag.y = e.clientY;
      return;
    }
    const position = drag.position + (drag.y - e.clientY) / drag.height;
    params.setPosition(id, drag.param, Math.min(1, Math.max(0, position)));
  }

  function end(): void {
    if (!drag) return;
    params.drag(id, drag.param, false);
    drag = null;
  }

  function release(e: PointerEvent): void {
    if (drag?.pointer !== e.pointerId) return;
    const { param, moved } = drag;
    end();
    if (moved || e.type !== "pointerup" || !settings.values.doubleTapZero) return;
    if (lastTap?.param === param && e.timeStamp - lastTap.at < DOUBLE_TAP_MS) {
      lastTap = null;
      void params.set(id, param, 0);
    } else {
      lastTap = { param, at: e.timeStamp };
    }
  }

  function key(e: KeyboardEvent, param: string): void {
    const setting = params.get(id, param);
    const sign = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[e.key];
    if (!setting || !sign || settings.values.concert) return;
    e.preventDefault();
    void params.set(id, param, setting.value + sign * (e.shiftKey ? BIG_STEP : STEP));
  }

  // Si la tarjeta se cierra a medio arrastrar, el control no se queda cogido.
  onDestroy(end);
</script>

<div class="geq" role="group" aria-label="EQ gráfico">
  {#each bands as { hz, param, setting, db } (param)}
    <div class="band">
      <span class="db mono" aria-hidden="true">{db === null ? "…" : text(db)}</span>
      <div
        class={["slot", { off: !setting || settings.values.concert }]}
        role="slider"
        tabindex="0"
        aria-label={`${hz} Hz`}
        aria-orientation="vertical"
        aria-valuemin={-15}
        aria-valuemax={15}
        aria-valuenow={db ?? 0}
        aria-valuetext={db === null ? "Sin leer" : `${text(db)} dB`}
        aria-disabled={!setting || settings.values.concert}
        style:--at={setting?.position ?? 0.5}
        onpointerdown={(e) => start(e, param)}
        onpointermove={move}
        onpointerup={release}
        onpointercancel={release}
        onlostpointercapture={release}
        onkeydown={(e) => key(e, param)}
      >
        <i class="track"></i>
        <i class="fill"></i>
        <i class="cap"></i>
      </div>
      <span class="hz mono" aria-hidden="true">{hz}</span>
    </div>
  {/each}
</div>

<style>
  .geq {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(34px, 1fr);
    min-width: 0;
    overflow-x: auto;
    padding-bottom: 4px;
    border-radius: 7px;
    background: var(--pz);
  }
  .band {
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 6px 0 2px;
  }
  .db,
  .hz {
    font-size: 10px;
    white-space: nowrap;
  }
  .hz {
    color: var(--mu);
  }
  .slot {
    position: relative;
    width: 100%;
    height: clamp(180px, 36vh, 320px);
    /* Deslizar en horizontal recorre las bandas sin mover ninguna. */
    touch-action: pan-x;
    cursor: grab;
  }
  .slot i {
    position: absolute;
    left: 50%;
    pointer-events: none;
    transform: translateX(-50%);
  }
  .track {
    top: 0;
    bottom: 0;
    width: 4px;
    border-radius: 2px;
    background: var(--ln);
  }
  /* Desde los 0 dB hasta el mando. */
  .fill {
    top: calc((1 - max(var(--at), 0.5)) * 100%);
    bottom: calc(min(var(--at), 0.5) * 100%);
    width: 4px;
    background: var(--ac);
  }
  .cap {
    top: calc((1 - var(--at)) * (100% - 12px));
    width: 24px;
    height: 12px;
    border-radius: 3px;
    background: var(--cap);
    box-shadow: 0 1px 4px #000a;
  }
  .off {
    opacity: 0.45;
    cursor: default;
  }
</style>
