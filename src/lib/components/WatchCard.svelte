<script lang="ts">
  // Spec 083: vigilante. Canales que rozan el maximo, no dan senal o suenan en
  // mute, cada uno con su arreglo.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { alerts } from "../stores/alerts.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { watch } from "../stores/watch.svelte";
  import { displayName } from "../strips";
  import { warningFor, WARNINGS } from "../watch";

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  // Sin mesa, lo ultimo oido ya no vale.
  const warnings = $derived(
    (alerts.lost ? [] : inputs).flatMap((strip) => {
      const heard = watch.heard[strip.id];
      const kind = heard && warningFor(heard, strip);
      return kind ? [{ strip, kind }] : [];
    }),
  );
  /** Aun no se puede decir que todo vaya bien. */
  const listening = $derived(!inputs.some((c) => watch.heard[c.id]?.full));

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
  <p>Mira las 16 entradas. Lo mismo sale en la campana de arriba, estés donde estés.</p>

  <h3>Ahora mismo</h3>
  {#if warnings.length === 0}
    <p class="muted-text">
      {alerts.lost ? "La mesa no responde." : listening ? "Escuchando…" : "Todo en orden."}
    </p>
  {:else}
    <ul>
      {#each warnings as { strip, kind } (strip.id)}
        <li>
          <span class="dot" style:background={(STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue}></span>
          <span class="text">
            {displayName(strip)}
            {WARNINGS[kind].title}
            <small class="muted-text">
              {kind === "clip" && !watch.hasGain(strip.id, strip.gain)
                ? WARNINGS.clip.noGain
                : WARNINGS[kind].hint}
            </small>
          </span>
          {#if kind === "muted"}
            <button onclick={() => watch.open(strip.id)} aria-label={`Abrir ${displayName(strip)}`}>
              Abrir
            </button>
          {:else if kind === "clip" && watch.hasGain(strip.id, strip.gain)}
            <button
              onclick={() => watch.lower(strip.id, strip.gain ?? 0)}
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
