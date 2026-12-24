<script lang="ts">
  // Specs 027 y 028: cuanto manda una tira a cada bus y efecto, y desde que punto.
  import { untrack } from "svelte";
  import { formatDb } from "../fader";
  import { links } from "../stores/links.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import {
    BUS_NUMBERS,
    FX_NUMBERS,
    SEND_TAPS,
    defaultName,
    hasFxSends,
    stripTitle,
  } from "../strips";
  import type { ChannelState } from "../types";
  import Level from "./Level.svelte";

  let { channel }: { channel: ChannelState } = $props();

  /** Cambios de punto para todos los de un tipo a la vez, como en la maqueta. */
  const ALL = [
    { tap: 3, label: "Escuchas en pre fader", fx: false },
    { tap: 4, label: "Efectos en post fader", fx: true },
    { tap: 1, label: "Escuchas antes del EQ", fx: false },
  ];

  const withFx = $derived(hasFxSends(channel.id));

  interface Row {
    key: string;
    code: string;
    name: string;
    /** "bus 2" o "efecto 1". */
    target: string;
    send: { level: number; db: number | null; tap: number } | undefined;
    /** Una copia exacta no se toca (spec 060). */
    locked: boolean;
    change: (value: number) => void;
    drag: (on: boolean) => void;
    setTap: (tap: number) => void;
  }

  function dragging(control: "send" | "fxsend", n: number, on: boolean): void {
    const id = `${channel.id}:${n}`;
    if (on) mixer.beginDrag(control, id);
    else mixer.endDrag(control, id);
  }

  /** El nombre que le haya puesto la mesa; el de fabrica ya lo dice el codigo. */
  function ownName(id: string): string {
    const name = mixer.strip(id)?.name ?? "";
    return name === defaultName(id) ? "" : name;
  }

  const buses = $derived(
    BUS_NUMBERS.map(
      (bus): Row => ({
        key: `b${bus}`,
        code: `B${bus}`,
        name: ownName(`bus${bus}`),
        target: `bus ${bus}`,
        send: mixer.send(channel.id, bus),
        locked: links.of(bus)?.mode === "exact",
        change: (value) => mixer.setSendLevel(channel.id, bus, value),
        drag: (on) => dragging("send", bus, on),
        setTap: (tap) => void mixer.setSendTap(channel.id, bus, tap),
      }),
    ),
  );

  const effects = $derived(
    (withFx ? FX_NUMBERS : []).map(
      (fx): Row => ({
        key: `fx${fx}`,
        code: `FX${fx}`,
        name: ownName(`fx${fx}`),
        target: `efecto ${fx}`,
        send: mixer.fxSend(channel.id, fx),
        locked: false,
        change: (value) => mixer.setFxSendLevel(channel.id, fx, value),
        drag: (on) => dragging("fxsend", fx, on),
        setTap: (tap) => void mixer.setFxSendTap(channel.id, fx, tap),
      }),
    ),
  );

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  untrack(() => {
    void mixer.loadChannelSends(channel.id);
    if (hasFxSends(channel.id)) void mixer.loadChannelFxSends(channel.id);
  });

  function setAll(tap: number, fx: boolean): void {
    for (const row of fx ? effects : buses) row.setTap(tap);
  }
</script>

{#snippet sendRow(row: Row)}
  <div class="row">
    <span class="name">
      <span class="mono">{row.code}</span>
      {row.name}
    </span>
    {#if row.send}
      <span class="mono db">{formatDb(row.send.db)}</span>
      <div class="level">
        <Level
          value={row.send.level}
          label={`Envío de ${stripTitle(channel.id)} al ${row.target}`}
          valueText={`${formatDb(row.send.db)} dB`}
          disabled={row.locked}
          onchange={row.change}
          ondrag={row.drag}
        />
      </div>
      <select
        class="field"
        aria-label={`Punto de envío al ${row.target}`}
        disabled={settings.values.concert}
        value={String(row.send.tap)}
        onchange={(e) => row.setTap(Number(e.currentTarget.value))}
      >
        {#each SEND_TAPS as tap, index (tap)}
          <option value={String(index)}>{tap}</option>
        {/each}
      </select>
    {:else}
      <span class="muted-text wait">Leyendo…</span>
    {/if}
  </div>
{/snippet}

<div class="card sends">
  <h2>Envíos</h2>
  <div class="all">
    {#each ALL.filter((o) => withFx || !o.fx) as option (option.label)}
      <button disabled={settings.values.concert} onclick={() => setAll(option.tap, option.fx)}>
        {option.label}
      </button>
    {/each}
  </div>
  {#each buses as row (row.key)}
    {@render sendRow(row)}
  {/each}
  {#if effects.length > 0}
    <h3>A los efectos</h3>
    {#each effects as row (row.key)}
      {@render sendRow(row)}
    {/each}
  {/if}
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
  h3 {
    font-size: 14px;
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
