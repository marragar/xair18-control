<script lang="ts">
  // Spec 080: la automezcla de la mesa. Aqui se enciende, se eligen los micros y
  // cuanto manda cada uno; la mezcla la hace la mesa.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { mixer } from "../stores/mixer.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { displayName } from "../strips";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const concert = $derived(settings.values.concert);

  /** 0 fuera, 1 el grupo que enciende la app, 2 el otro. */
  const groupOf = (id: string) => params.get(id, "automix.group")?.value;
  const members = $derived(inputs.filter((c) => (groupOf(c.id) ?? 0) > 0));

  onMount(() => {
    const reads = [
      params.load("lr", "automix"),
      ...inputs.map((c) => params.load(c.id, "automix")),
    ];
    return () => {
      for (const forget of reads) forget();
    };
  });
</script>

<div class="card column">
  <h2>Automezcla de voces</h2>
  <ParamSwitch id="lr" param="automix.on" label="Automezcla" on="activada" off="desactivada" />
  <p>
    Abre solo el micro de quien habla y baja los demás: para presentaciones y charlas. La mezcla la
    hace la mesa; aquí eliges los micros y quién tiene prioridad.
  </p>
  {#if concert}
    <p class="warn">En modo concierto no se cambia la automezcla.</p>
  {/if}

  <h3>Micros</h3>
  <ul class="mics">
    {#each inputs as strip (strip.id)}
      {@const group = groupOf(strip.id)}
      <li>
        <button
          aria-pressed={(group ?? 0) > 0}
          disabled={group === undefined || concert}
          onclick={() => params.set(strip.id, "automix.group", group ? 0 : 1)}
        >
          <span class="dot" style:background={(STRIP_COLORS[strip.color] ?? STRIP_COLORS[0]).hue}></span>
          <span class="name">{displayName(strip)}</span>
          {#if group === 2}<small>grupo Y</small>{/if}
        </button>
      </li>
    {/each}
  </ul>
  {#if members.some((c) => groupOf(c.id) === 2)}
    <p class="muted-text">
      Los del grupo Y se pusieron desde otra app: el interruptor de arriba no los enciende.
    </p>
  {/if}

  <h3>Prioridad</h3>
  {#if members.length === 0}
    <p class="muted-text">Elige los micros que hablan.</p>
  {:else}
    <div class="weights">
      {#each members as strip (strip.id)}
        <ParamSlider
          id={strip.id}
          param="automix.weight"
          label={displayName(strip)}
          unit="+dB"
          home={0.5}
        />
      {/each}
    </div>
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
  .warn {
    color: var(--am);
  }
  .mics {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .mics li {
    min-width: 0;
  }
  .mics button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 44px;
  }
  .mics button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border: 1px solid var(--ink);
    border-radius: 50%;
  }
  .name {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  small {
    font-size: 12px;
  }
  .weights {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 10px 30px;
  }
</style>
