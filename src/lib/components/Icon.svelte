<script lang="ts">
  let { path }: { path: string } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true">
  <path d={path} />
</svg>

<style>
  svg {
    flex: none;
    width: 22px;
    height: 22px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
