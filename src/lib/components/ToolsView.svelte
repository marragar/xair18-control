<script lang="ts">
  // "Herramientas": copiar escuchas (spec 060), tempo para el delay (spec 082) y
  // que ha cambiado desde la escena (spec 085).
  import CopyMixes from "./CopyMixes.svelte";
  import DifferencesCard from "./DifferencesCard.svelte";
  import TempoCard from "./TempoCard.svelte";
</script>

<section>
  <CopyMixes />
  <TempoCard />
  <DifferencesCard />
  <p class="muted-text">El resto de herramientas todavía no está disponible.</p>
</section>

<style>
  section {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    max-width: 900px;
    overflow-y: auto;
  }
  section > :global(*) {
    flex: none;
  }
</style>
