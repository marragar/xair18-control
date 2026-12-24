<script lang="ts">
  // Spec 054: si un canal escucha su conector o el USB.
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";

  let { id, label }: { id: string; label: string } = $props();

  const setting = $derived(params.get(id, "usb.input"));

  // Vuelve a pedirlo cuando se olvida lo leido, como al cargar una escena.
  $effect(() => {
    if (!params.get(id, "usb.input")) return params.load(id, "preamp");
  });
</script>

<div class="segmented" role="group" aria-label={label}>
  {#each ["Analógica", "USB"] as name, value (name)}
    <button
      aria-pressed={setting?.value === value}
      disabled={!setting || settings.values.concert}
      onclick={() => params.set(id, "usb.input", value)}
    >
      {name}
    </button>
  {/each}
</div>
