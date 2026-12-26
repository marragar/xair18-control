<script lang="ts">
  // Spec 065: medir la sala con ruido rosa y ver la EQ propuesta antes de aplicarla.
  import { onDestroy } from "svelte";
  import { formatDb } from "../fader";
  import { feedback, sourceName } from "../stores/feedback.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { room } from "../stores/room.svelte";
  import { settings } from "../stores/settings.svelte";
  import { stripLabel } from "../strips";
  import { formatValue } from "../units";

  const concert = $derived(settings.values.concert);
  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const changes = $derived(
    (room.proposal?.gains ?? []).flatMap((db, i) =>
      db === 0 ? [] : [`${formatValue(room.proposal!.hz[i], "Hz")}: ${formatDb(db)} dB`],
    ),
  );

  // Al irse de la pantalla no se deja el ruido sonando.
  onDestroy(() => room.cancel());
</script>

{#snippet bars(title: string, values: (number | null)[], range: number)}
  <figure>
    <figcaption>{title} <span class="muted-text">(±{range} dB)</span></figcaption>
    <div class="bars" aria-hidden="true">
      {#each values as value, i (i)}
        {@const size = (Math.min(range, Math.abs(value ?? 0)) / range) * 50}
        <span class={{ none: value === null }}>
          <i style:height={`${size}%`} style:bottom={(value ?? 0) >= 0 ? "50%" : `${50 - size}%`}></i>
        </span>
      {/each}
    </div>
    <div class="scale mono muted-text" aria-hidden="true">
      <span>20 Hz</span><span>200</span><span>2k</span><span>20k</span>
    </div>
  </figure>
{/snippet}

<div class="card column">
  <h2>Auto EQ de sala</h2>
  <p>
    Pon un micrófono de medición donde está el público. Sonará ruido rosa unos segundos y verás
    la EQ propuesta antes de aplicarla.
  </p>
  {#if concert}
    <p class="warn">En modo concierto no se mide la sala ni se cambia su ecualizador.</p>
  {/if}
  <label>
    Canal del micro
    <select class="field" bind:value={room.mic} disabled={room.measuring}>
      {#each inputs as strip (strip.id)}
        <option value={strip.id}>{stripLabel(strip.id)} {sourceName(strip.id)}</option>
      {/each}
    </select>
  </label>
  <label>
    Curva
    <select
      class="field"
      value={room.warm ? "warm" : "flat"}
      disabled={room.measuring}
      onchange={(e) => (room.warm = e.currentTarget.value === "warm")}
    >
      <option value="flat">Plana</option>
      <option value="warm">Con más graves y agudos suaves</option>
    </select>
  </label>
  <label class="check">
    <input type="checkbox" bind:checked={room.ownNoise} disabled={room.measuring} />
    El ruido sale de este equipo
  </label>
  {#if room.ownNoise}
    <label>
      Volumen del ruido: {room.volume} dB
      <input type="range" min="-40" max="-6" step="1" bind:value={room.volume} disabled={room.measuring} />
    </label>
    <p class="muted-text">
      Conecta la salida de audio de este equipo a la mesa y que suene por el principal. Empieza con
      los altavoces bajos.
    </p>
  {:else}
    <p class="muted-text">Pon tú el ruido rosa en el principal cuando diga «Midiendo con ruido rosa»: tienes 5 segundos.</p>
  {/if}

  {#if room.micOpen}
    <p class="warn" role="alert">{sourceName(room.mic)} suena en el principal y se acoplaría.</p>
    <button onclick={() => mixer.toggleMute(room.mic)}>Silenciar {sourceName(room.mic)}</button>
  {:else if feedback.on}
    <p class="warn">Para el detector de acoples antes de medir: usan el mismo analizador.</p>
  {/if}

  {#if room.measuring}
    <p role="status">{room.step}</p>
    <button onclick={() => room.cancel()}>Cancelar</button>
  {:else}
    <button class="primary" disabled={concert || room.micOpen || feedback.on} onclick={() => room.start()}>
      {room.proposal ? "Medir otra vez" : "Empezar medición"}
    </button>
    <p role="status">{room.message}</p>
  {/if}
</div>

{#if room.proposal}
  <div class="card column">
    <h2>EQ propuesta</h2>
    {@render bars("Lo que suena en la sala", room.proposal.response, 12)}
    {@render bars("Corrección", room.proposal.gains, 9)}
    <p>{changes.length ? changes.join(" · ") : "No hace falta cambiar nada."}</p>
    <p class="muted-text">
      Se aplica en el ecualizador gráfico del principal: sustituye lo que tenga y el paramétrico
      deja de actuar.
    </p>
    <div class="actions">
      <button class="primary" disabled={concert} onclick={() => room.apply()}>Aplicar al principal</button>
      <button onclick={() => room.discard()}>Descartar</button>
    </div>
  </div>
{/if}

<style>
  .column {
    display: grid;
    flex: none;
    gap: 10px;
    justify-items: start;
  }
  button {
    min-height: 44px;
  }
  .primary,
  .primary:hover:not(:disabled) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  label {
    display: grid;
    gap: 4px;
    max-width: 100%;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
  }
  select {
    max-width: 100%;
  }
  .warn {
    color: var(--am);
  }
  figure {
    width: 100%;
    margin: 0;
  }
  .bars {
    display: flex;
    gap: 1px;
    height: 100px;
    margin-top: 4px;
    padding: 0 4px;
    border-radius: 7px;
    background: var(--pz);
  }
  .bars span {
    position: relative;
    flex: 1;
  }
  .bars span::after {
    content: "";
    position: absolute;
    top: 50%;
    right: 0;
    left: 0;
    height: 1px;
    background: var(--ln);
  }
  .bars .none {
    opacity: 0.3;
  }
  .bars i {
    position: absolute;
    right: 0;
    left: 0;
    background: var(--ac);
  }
  .scale {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  @media (max-width: 699.98px), (pointer: coarse) {
    input[type="range"] {
      min-height: 44px;
    }
  }
</style>
