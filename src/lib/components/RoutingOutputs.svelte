<script lang="ts">
  // Specs 055 a 057: una lista por salida, con lo que sale por ella.
  import { outputName, sourceGroups } from "../routes";
  import { mixer } from "../stores/mixer.svelte";
  import { routing } from "../stores/routing.svelte";
  import { settings } from "../stores/settings.svelte";
  import type { OutputKind } from "../types";

  let { outputs }: { outputs: { kind: OutputKind; count: number }[] } = $props();

  const name = (id: string) => mixer.strip(id)?.name ?? "";
  const rows = $derived(
    outputs.flatMap(({ kind, count }) => {
      const groups = sourceGroups(kind, name);
      return Array.from({ length: count }, (_, i) => ({ kind, number: i + 1, groups }));
    }),
  );

  // Vuelve a pedirlas cuando se olvida lo leido, como al cargar una escena.
  $effect(() => {
    const cancel = outputs
      .filter(({ kind }) => routing.get(kind, 1) === undefined)
      .map(({ kind }) => routing.load(kind));
    return () => cancel.forEach((stop) => stop());
  });
</script>

<ul>
  {#each rows as { kind, number, groups } (`${kind}${number}`)}
    {@const source = routing.get(kind, number)}
    <li class="card">
      <span>{outputName(kind, number)}</span>
      <select
        class="field"
        aria-label={`Qué sale por ${outputName(kind, number)}`}
        value={source}
        disabled={source === undefined || settings.values.concert}
        onchange={(e) => routing.set(kind, number, Number(e.currentTarget.value))}
      >
        {#each groups as group (group.title)}
          <optgroup label={group.title}>
            {#each group.options as { value, label } (value)}
              <option {value}>{label}</option>
            {/each}
          </optgroup>
        {/each}
      </select>
    </li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-width: 0;
    padding: 8px 12px;
  }
  select {
    width: 170px;
    min-width: 0;
  }
</style>
