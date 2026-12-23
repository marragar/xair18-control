<script lang="ts">
  // "Herramientas". De momento solo hay una (spec 060).
  import CopyMixes from "./CopyMixes.svelte";
</script>

<section>
  <CopyMixes />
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
