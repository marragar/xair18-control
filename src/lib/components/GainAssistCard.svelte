<script lang="ts">
  // Spec 059: un interruptor general. La compensacion la hace la app al mover la
  // ganancia en el previo de cualquier canal.
  import { settings } from "../stores/settings.svelte";

  const on = $derived(settings.values.gainAssist);
</script>

<div class="card assist">
  <h2>GainAssist</h2>
  <button aria-pressed={on} onclick={() => settings.set("gainAssist", !on)}>
    GainAssist: {on ? "activado" : "desactivado"}
  </button>
  <p>
    Cambias la ganancia y la mezcla suena igual: compensa el fader, los envíos que salen antes
    del fader y los umbrales de gate y compresor. Pruébalo en el previo de cualquier canal.
  </p>
  <p class="muted-text">
    Solo compensa los cambios que hagas desde esta app. Si la entrada del canal es el USB, o un
    gate o un compresor escuchan a otro canal, eso no se toca.
  </p>
</div>

<style>
  .assist {
    display: grid;
    justify-items: start;
    gap: 12px;
  }
  button {
    min-height: 44px;
  }
  .assist button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>
