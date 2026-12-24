<script lang="ts">
  // Spec 083: vigilante. Canales que rozan el maximo, no dan senal o suenan en
  // mute, cada uno con su arreglo.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { watch } from "../stores/watch.svelte";
  import { displayName } from "../strips";
  import { warningFor, type WarningKind } from "../watch";

  const STEP_DB = 3;
  const TEXT: Record<WarningKind, { title: string; hint: string }> = {
    clip: { title: "roza el máximo", hint: `Baja ${STEP_DB} dB de ganancia` },
    silent: { title: "casi no da señal", hint: "Mira el cable o el micro. El fader está abierto" },
    muted: { title: "suena, pero está en mute", hint: "Puede que se te haya olvidado abrirlo" },
  };

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const warnings = $derived(
    inputs.flatMap((strip) => {
      const heard = watch.heard[strip.id];
      const kind = heard && warningFor(heard, strip);
      return kind ? [{ strip, kind }] : [];
    }),
  );
  /** Aun no se puede decir que todo vaya bien. */
  const listening = $derived(!inputs.some((c) => watch.heard[c.id]?.full));

  /** Con la entrada en USB o sin previo, no hay ganancia que bajar. */
  function hasGain(id: string, gain: number | null): boolean {
    return gain !== null && !((params.get(id, "usb.input")?.value ?? 0) > 0);
  }

  function lower(id: string, gain: number): void {
    mixer.setGain(id, gain - STEP_DB);
    watch.forget(id);
  }

  function open(id: string): void {
    void mixer.toggleMute(id);
    watch.forget(id);
  }

  function show(id: string): void {
    nav.selected = id;
    nav.section = "channel";
  }

  onMount(() => {
    const reads = inputs.map((c) => params.load(c.id, "preamp"));
    const stop = watch.start();
    return () => {
      for (const forget of reads) forget();
      stop();
    };
  });
</script>

<div class="card column">
  <h2>Vigilante</h2>
  <p>Mira las 16 entradas mientras tienes esta pantalla abierta.</p>

  <h3>Ahora mismo</h3>
  {#if warnings.length === 0}
    <p class="muted-text">{listening ? "Escuchando…" : "Todo en orden."}</p>
  {:else}
    <ul>
      {#each warnings as { strip, kind } (strip.id)}
        <li>
          <span class="dot" style:background={(STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue}></span>
          <span class="text">
            {displayName(strip)}
            {TEXT[kind].title}
            <small class="muted-text">
              {kind === "clip" && !hasGain(strip.id, strip.gain)
                ? "No tiene ganancia: baja la señal donde se genera"
                : TEXT[kind].hint}
            </small>
          </span>
          {#if kind === "muted"}
            <button onclick={() => open(strip.id)} aria-label={`Abrir ${displayName(strip)}`}>
              Abrir
            </button>
          {:else if kind === "clip" && hasGain(strip.id, strip.gain)}
            <button
              onclick={() => lower(strip.id, strip.gain ?? 0)}
              disabled={settings.values.concert}
              aria-label={`Bajar ${displayName(strip)}`}
            >
              Bajar
            </button>
          {:else}
            <button onclick={() => show(strip.id)} aria-label={`Ver canal ${displayName(strip)}`}>
              Ver canal
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .column {
    display: grid;
    gap: 10px;
  }
  h3 {
    font-size: 15px;
    font-weight: 600;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 52px;
    padding: 4px 0;
    border-top: 1px solid var(--pz);
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  small {
    display: block;
    font-size: 13px;
  }
  button {
    flex: none;
    min-width: 96px;
    min-height: 44px;
  }
</style>
