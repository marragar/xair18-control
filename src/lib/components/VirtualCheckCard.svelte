<script lang="ts">
  // Spec 084: prueba sin musicos, con la grabacion del ensayo por USB.
  import { onMount } from "svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { virtualCheck } from "../stores/virtual-check.svelte";
  import { displayName } from "../strips";

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const concert = $derived(settings.values.concert);
  const sources = $derived(inputs.map((c) => params.get(c.id, "usb.input")?.value));
  const known = $derived(sources.every((s) => s !== undefined));
  const usb = $derived(inputs.filter((_, i) => (sources[i] ?? 0) > 0));
  const on = $derived(known && usb.length === inputs.length);

  function toggle(): void {
    void virtualCheck.set(
      inputs.map((c) => c.id),
      !on,
    );
  }

  onMount(() => {
    virtualCheck.open();
    const reads = inputs.map((c) => params.load(c.id, "preamp"));
    return () => {
      for (const forget of reads) forget();
    };
  });
</script>

<div class="card column">
  <h2>Prueba sin músicos</h2>
  <button
    class="switch"
    aria-pressed={on}
    disabled={!known || concert || virtualCheck.busy}
    onclick={toggle}
  >
    Todos los canales desde el ordenador: {known ? (on ? "sí" : "no") : "…"}
  </button>
  <p>
    Graba los 16 canales por USB en el ensayo. Luego, con esto activado, la mesa recibe la grabación
    en vez de los micros y puedes mezclar con calma sin nadie tocando. Para grabar y reproducir usa
    otro programa.
  </p>
  {#if concert}
    <p class="warn">En modo concierto no se cambia la fuente de los canales.</p>
  {/if}
  {#if on}
    <p class="muted-text">
      {virtualCheck.saved
        ? "Al apagarlo, cada canal vuelve a la fuente que tenía."
        : "No hay anotado de dónde venía cada canal: al apagarlo vuelven a la entrada analógica."}
    </p>
  {:else if usb.length > 0}
    <p class="muted-text">Ahora escuchan el ordenador: {usb.map(displayName).join(", ")}.</p>
  {/if}
</div>

<style>
  .column {
    display: grid;
    gap: 10px;
  }
  .switch {
    min-height: 52px;
  }
  .switch[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .warn {
    color: var(--am);
  }
</style>
