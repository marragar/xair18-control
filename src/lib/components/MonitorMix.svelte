<script lang="ts">
  // Spec 047: cuanto se oye cada canal en un bus, mas el volumen del bus. Lo usan
  // "Escuchas", el modo bloqueado y la escucha que se sirve a los musicos.
  import { untrack } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { formatDb } from "../fader";
  import { mixer } from "../stores/mixer.svelte";
  import { displayName, hasSends, stripLabel, stripTitle } from "../strips";
  import Level from "./Level.svelte";

  /** Sin `master` no se ofrece el volumen del bus (spec 077). */
  let { bus, master: withMaster = true }: { bus: number; master?: boolean } = $props();

  const master = $derived(mixer.strip(`bus${bus}`));
  const rows = $derived(
    mixer.channels
      .filter((c) => hasSends(c.id))
      .map((strip) => ({
        strip,
        hue: (STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue,
        send: mixer.send(strip.id, bus),
      })),
  );

  // Se monta de nuevo con cada bus: basta con leer una vez.
  untrack(() => void mixer.loadBusSends(bus));

  function drag(kind: "send" | "fader", id: string, on: boolean): void {
    if (on) mixer.beginDrag(kind, id);
    else mixer.endDrag(kind, id);
  }
</script>

<div class="mix">
  {#if master && withMaster}
    <div class="card master">
      <strong>Volumen de {displayName(master)}</strong>
      <span class="mono">{formatDb(master.db)}</span>
      <button
        class="mute"
        aria-label={`Mute ${stripTitle(master.id)}`}
        aria-pressed={master.muted}
        onclick={() => mixer.toggleMute(master.id)}
      >
        Mute
      </button>
      <div class="level">
        <Level
          value={master.fader}
          label={`Volumen del bus ${bus}`}
          valueText={`${formatDb(master.db)} dB`}
          onchange={(v) => mixer.setFader(master.id, v)}
          ondrag={(on) => drag("fader", master.id, on)}
        />
      </div>
    </div>
  {/if}

  <div class="card">
    <h2>Cuánto se oye cada canal en {master ? displayName(master) : `el bus ${bus}`}</h2>
    <div class="rows">
      {#each rows as { strip, hue, send } (strip.id)}
        <div class="row">
          <span class="name">
            <span class="dot" style:background={hue} aria-hidden="true"></span>
            <span class="mono tag">{stripLabel(strip.id)}</span>
            <span class="text">{displayName(strip)}</span>
            {#if strip.muted}<span class="off">Mute</span>{/if}
          </span>
          <span class="mono db">{send ? formatDb(send.db) : "…"}</span>
          <div class="level">
            {#if send}
              <Level
                value={send.level}
                label={`${displayName(strip)} en el bus ${bus}`}
                valueText={`${formatDb(send.db)} dB`}
                {hue}
                onchange={(v) => mixer.setSendLevel(strip.id, bus, v)}
                ondrag={(on) => drag("send", `${strip.id}:${bus}`, on)}
              />
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .mix {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    overflow-y: auto;
  }
  .mix > * {
    flex: none;
  }
  .master {
    position: sticky;
    top: 0;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 4px 12px;
    border-bottom: 1px solid var(--ln);
  }
  .master .level {
    grid-column: 1 / -1;
  }
  .mute {
    min-width: 72px;
    font-weight: 600;
  }
  .mute[aria-pressed="true"] {
    background: var(--ro);
    color: var(--on-ro);
  }
  h2 {
    margin-bottom: 14px;
  }
  .rows {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px 34px;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 2px 10px;
  }
  .row .level {
    grid-column: 1 / -1;
    height: 36px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .dot {
    flex: none;
    width: 12px;
    height: 12px;
    border-radius: 3px;
  }
  .tag {
    font-size: 13px;
    color: var(--mu);
  }
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .off {
    padding: 0 5px;
    border-radius: 4px;
    background: var(--ro);
    color: var(--on-ro);
    font-size: 12px;
  }
  .db {
    font-size: 14px;
  }
</style>
