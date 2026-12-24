<script lang="ts">
  // Spec 064: que se vigila, que hacer al oir un acople y lo que se ha cortado.
  import { feedback, sourceName } from "../stores/feedback.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { CHOICES, settings } from "../stores/settings.svelte";
  import { stripLabel } from "../strips";
  import { formatDb } from "../fader";
  import { formatValue } from "../units";
  import SpectrumPanel from "./SpectrumPanel.svelte";

  const NOTES = {
    warn: "Solo te dice qué frecuencia está a punto de acoplar.",
    propose: "Te prepara el corte y tú decides si lo aplicas.",
    auto: "Corta solo, estrecho y sin pasar del tope. Todo queda apuntado abajo.",
  };

  // Lo que se puede escuchar: el principal, los buses y los canales.
  const sources = $derived([
    ...mixer.channels.filter((c) => c.id === "lr"),
    ...mixer.channels.filter((c) => c.id.startsWith("bus")),
    ...mixer.channels.filter((c) => c.id.startsWith("ch")),
  ]);
  const source = $derived(settings.values.feedbackSource);
  const shown = $derived(feedback.channel ?? (source === "turns" ? "lr" : source));
</script>

<div class="card column">
  <h2>Detector de acoples</h2>
  <button
    class="watch"
    aria-pressed={feedback.on}
    onclick={() => (feedback.on ? feedback.stop() : feedback.start())}
  >
    {feedback.on ? "Vigilando ahora" : "Vigilar ahora"}
  </button>
  <label>
    Escuchar
    <select
      class="field"
      value={source}
      onchange={(e) => {
        settings.set("feedbackSource", e.currentTarget.value);
        feedback.retune();
      }}
    >
      <option value="turns">Por turnos: principal y buses</option>
      {#each sources as strip (strip.id)}
        <option value={strip.id}>{stripLabel(strip.id)} {sourceName(strip.id)}</option>
      {/each}
    </select>
  </label>
  <div class="choice" role="group" aria-label="Cuando encuentre algo">
    <span>Cuando encuentre algo</span>
    {#each CHOICES.feedbackMode as [value, title] (value)}
      <button
        aria-pressed={settings.values.feedbackMode === value}
        onclick={() => settings.set("feedbackMode", value)}
      >
        {title}
      </button>
    {/each}
  </div>
  <p class="muted-text">{NOTES[settings.values.feedbackMode]}</p>
  <div class="choice" role="group" aria-label="Cortar como mucho">
    <span>Cortar como mucho</span>
    {#each CHOICES.feedbackMax as [value, title] (value)}
      <button
        aria-pressed={settings.values.feedbackMax === value}
        onclick={() => settings.set("feedbackMax", value)}
      >
        {title}
      </button>
    {/each}
  </div>
</div>

<div class="card column">
  <h2>Lo que oye ahora</h2>
  {#if feedback.on}
    <p>{sourceName(shown)}</p>
    <SpectrumPanel
      id={shown}
      marker={feedback.howls[0]?.hz ?? null}
      what="Posible acople"
    />
    <ul>
      {#each feedback.howls as howl (howl.hz)}
        <li>
          <span>
            <strong class="mono">{formatValue(howl.hz, "Hz")}</strong>
            {howl.growing ? "Sube sin parar" : "Destaca"}
          </span>
          {#if settings.values.feedbackMode !== "warn"}
            <button onclick={() => feedback.channel && feedback.cut(feedback.channel, howl.hz)}>
              Cortar 3 dB
            </button>
          {/if}
        </li>
      {:else}
        <li class="muted-text">Nada que destaque.</li>
      {/each}
    </ul>
  {:else}
    <p class="muted-text">Activa «Vigilar ahora» para ver lo que oye.</p>
  {/if}
  <p role="status">{feedback.message}</p>
</div>

<div class="card column">
  <h2>Cortes hechos</h2>
  <ul>
    {#each feedback.log as cut, at (feedback.log.length - at)}
      <li>
        <span class="mono">{formatValue(cut.hz, "Hz")}, {formatDb(cut.db)} dB</span>
        <span class="muted-text">{sourceName(cut.id)}, {cut.at}</span>
      </li>
    {:else}
      <li class="muted-text">Ninguno.</li>
    {/each}
  </ul>
</div>

<style>
  .column {
    display: grid;
    flex: none;
    gap: 10px;
  }
  button {
    min-height: 44px;
  }
  .watch {
    justify-self: start;
  }
  .column button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  label {
    display: grid;
    gap: 4px;
    justify-items: start;
  }
  select {
    max-width: 100%;
  }
  .choice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .choice span {
    margin-right: auto;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
</style>
