<script lang="ts">
  // Spec 179: que es un efecto, en que equipo se inspira y para que sirve.
  import { effectInfo, variantNote } from "../effect-info";

  let { type }: { type: number } = $props();

  const info = $derived(effectInfo(type));
  const variant = $derived(variantNote(type));
</script>

{#if info}
  <div class="sheet">
    <p>{info.about}</p>
    <dl>
      {#if info.like}
        <dt>Inspirado en</dt>
        <dd>{info.like}</dd>
      {/if}
      <dt>Para qué</dt>
      <dd>{info.use}</dd>
    </dl>
    {#if variant}<p class="muted-text">{variant}</p>{/if}
  </div>
{/if}

<style>
  .sheet {
    display: grid;
    gap: 8px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
    margin: 0;
  }
  dt {
    color: var(--mu);
  }
  dd {
    margin: 0;
  }
</style>
