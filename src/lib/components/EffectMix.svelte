<script lang="ts">
  // Spec 036: quien manda a un efecto y cuanto vuelve a la mezcla. Se monta de
  // nuevo al cambiar de procesador.
  import { untrack } from "svelte";
  import { formatDb } from "../fader";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { displayName, hasFxSends, stripLabel, stripTitle } from "../strips";
  import Level from "./Level.svelte";

  let { fx }: { fx: number } = $props();

  // Quien ha mandado algo mientras se miraba: bajar un envio a cero no lo quita
  // de la lista a mitad de arrastre.
  // Sin reactividad a proposito: se rellena dentro del $derived.
  const seen = new Set<string>();

  const senders = $derived(
    mixer.channels
      .filter((c) => hasFxSends(c.id))
      .flatMap((channel) => {
        const send = mixer.fxSend(channel.id, fx);
        if (!send) return [];
        if (send.level > 0) seen.add(channel.id);
        return seen.has(channel.id) ? [{ channel, send }] : [];
      }),
  );
  const back = $derived(mixer.strip(`fx${fx}`));
  let read = $state(false);

  untrack(() => void mixer.loadFxSends(fx).then(() => (read = true)));

  function drag(control: "fader" | "fxsend", id: string, on: boolean): void {
    if (on) mixer.beginDrag(control, id);
    else mixer.endDrag(control, id);
  }

  function openFaders(): void {
    nav.sendTo = { kind: "fx", n: fx };
    nav.go("mix");
  }
</script>

<div class="card mix">
  <h2>Quién manda a este efecto</h2>
  {#each senders as { channel, send } (channel.id)}
    <div class="row">
      <span class="name">
        <span class="mono">{stripLabel(channel.id)}</span>
        {displayName(channel)}
      </span>
      <span class="mono">{formatDb(send.db)}</span>
      <div class="level">
        <Level
          value={send.level}
          label={`Envío de ${stripTitle(channel.id)} al efecto ${fx}`}
          valueText={`${formatDb(send.db)} dB`}
          onchange={(v) => mixer.setFxSendLevel(channel.id, fx, v)}
          ondrag={(on) => drag("fxsend", `${channel.id}:${fx}`, on)}
        />
      </div>
    </div>
  {:else}
    <p class="muted-text">{read ? "Nadie le manda todavía." : "Leyendo…"}</p>
  {/each}
  <button onclick={openFaders}>Abrir sus envíos en la mezcla</button>

  {#if back}
    <div class="row return">
      <span class="name">Vuelta a la mezcla</span>
      <span class="mono">{formatDb(back.db)}</span>
      <div class="level">
        <Level
          value={back.fader}
          label={`Vuelta del efecto ${fx}`}
          valueText={`${formatDb(back.db)} dB`}
          onchange={(v) => mixer.setFader(back.id, v)}
          ondrag={(on) => drag("fader", back.id, on)}
        />
      </div>
    </div>
    <button
      class="mute"
      aria-pressed={back.muted}
      aria-label={`Mute de la vuelta del efecto ${fx}`}
      onclick={() => mixer.toggleMute(back.id)}
    >
      Mute
    </button>
  {/if}
</div>

<style>
  .mix {
    display: grid;
    gap: 12px;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0 10px;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .level {
    grid-column: 1 / -1;
  }
  .return {
    padding-top: 12px;
    border-top: 1px solid var(--ln);
  }
  .mute[aria-pressed="true"] {
    background: var(--ro);
    color: var(--on-ro);
  }
</style>
