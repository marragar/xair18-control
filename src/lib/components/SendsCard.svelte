<script lang="ts">
  // Spec 027: cuanto manda una tira a cada bus y desde que punto.
  import { untrack } from "svelte";
  import { formatDb } from "../fader";
  import { links } from "../stores/links.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import { BUS_NUMBERS, SEND_TAPS, defaultName, stripTitle } from "../strips";
  import type { ChannelState } from "../types";
  import Level from "./Level.svelte";

  let { channel }: { channel: ChannelState } = $props();

  /** Cambios de punto para los seis buses a la vez, como en la maqueta. */
  const ALL = [
    { tap: 3, label: "Escuchas en pre fader" },
    { tap: 1, label: "Escuchas antes del EQ" },
  ];

  const rows = $derived(
    BUS_NUMBERS.map((bus) => {
      const strip = mixer.strip(`bus${bus}`);
      return {
        bus,
        name: strip?.name || defaultName(`bus${bus}`),
        send: mixer.send(channel.id, bus),
      };
    }),
  );

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  untrack(() => void mixer.loadChannelSends(channel.id));

  function setAll(tap: number): void {
    for (const bus of BUS_NUMBERS) void mixer.setSendTap(channel.id, bus, tap);
  }
</script>

<div class="card sends">
  <h2>Envíos</h2>
  <div class="all">
    {#each ALL as option (option.tap)}
      <button disabled={settings.values.concert} onclick={() => setAll(option.tap)}>
        {option.label}
      </button>
    {/each}
  </div>
  {#each rows as row (row.bus)}
    <div class="row">
      <span class="name">
        <span class="mono">B{row.bus}</span>
        {row.name === `Bus ${row.bus}` ? "" : row.name}
      </span>
      {#if row.send}
        <span class="mono db">{formatDb(row.send.db)}</span>
        <div class="level">
          <Level
            value={row.send.level}
            label={`Envío de ${stripTitle(channel.id)} al bus ${row.bus}`}
            valueText={`${formatDb(row.send.db)} dB`}
            disabled={links.of(row.bus)?.mode === "exact"}
            onchange={(v) => mixer.setSendLevel(channel.id, row.bus, v)}
            ondrag={(on) =>
              on
                ? mixer.beginDrag("send", `${channel.id}:${row.bus}`)
                : mixer.endDrag("send", `${channel.id}:${row.bus}`)}
          />
        </div>
        <select
          class="field"
          aria-label={`Punto de envío al bus ${row.bus}`}
          disabled={settings.values.concert}
          value={String(row.send.tap)}
          onchange={(e) => mixer.setSendTap(channel.id, row.bus, Number(e.currentTarget.value))}
        >
          {#each SEND_TAPS as tap, index (tap)}
            <option value={String(index)}>{tap}</option>
          {/each}
        </select>
      {:else}
        <span class="muted-text wait">Leyendo…</span>
      {/if}
    </div>
  {/each}
</div>

<style>
  .sends {
    display: grid;
    gap: 12px;
  }
  .all {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 112px;
    grid-template-areas:
      "name db tap"
      "level level tap";
    align-items: center;
    gap: 0 10px;
  }
  .name {
    grid-area: name;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .db {
    grid-area: db;
    font-size: 14px;
  }
  .level {
    grid-area: level;
  }
  select {
    grid-area: tap;
    font-size: 14px;
    padding: 0 4px;
  }
  .wait {
    grid-column: 2 / -1;
  }
</style>
