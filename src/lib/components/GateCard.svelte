<script lang="ts">
  // Spec 023: puerta de ruido de una entrada.
  import { onMount } from "svelte";
  import { GATE_MODES, keyStrip } from "../dynamics";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { stripTitle } from "../strips";
  import type { ChannelState } from "../types";
  import KeyFilter from "./KeyFilter.svelte";
  import LevelHistory from "./LevelHistory.svelte";
  import ParamSelect from "./ParamSelect.svelte";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";
  import SpectrumPanel from "./SpectrumPanel.svelte";

  let {
    channel,
    expanded = false,
  }: { channel: ChannelState; /** Se ve sola, con sitio para el espectro. */ expanded?: boolean } =
    $props();
  const id = $derived(channel.id);

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  onMount(() => params.load(channel.id, "gate"));

  const mode = $derived(GATE_MODES[params.get(id, "gate.mode")?.value ?? 3]);
  const heard = $derived(keyStrip(id, params.get(id, "gate.key")?.value ?? 0));
  const threshold = $derived(params.get(id, "gate.threshold")?.value);
  const filter = $derived(
    params.get(id, "gate.filter.on")?.value
      ? (params.get(id, "gate.filter.freq")?.value ?? null)
      : null,
  );
</script>

<div class="card gate">
  <div class="title">
    <h2>Gate</h2>
    <ParamSwitch {id} param="gate.on" label="Gate" brief />
  </div>
  <ParamSelect {id} param="gate.mode" label="Modo" options={GATE_MODES} segmented />
  <LevelHistory
    strip={heard}
    {threshold}
    {id}
    by="gate"
    label={`Nivel de ${stripTitle(heard)} en los últimos segundos y umbral`}
  />
  <ParamSlider {id} param="gate.threshold" label="Umbral" unit="dB" />
  <ParamSlider
    {id}
    param="gate.range"
    label="Cuánto baja como mucho"
    unit="dB"
    disabled={mode.startsWith("Exp")}
  />
  <ParamSlider {id} param="gate.attack" label="Ataque" unit="ms" />
  <ParamSlider {id} param="gate.hold" label="Hold" unit="ms" />
  <ParamSlider {id} param="gate.release" label="Release" unit="ms" />
  {#if expanded && settings.values.spectrum}
    <!-- De lo que escucha el gate, que puede ser otra tira. -->
    <SpectrumPanel id={heard} marker={filter} what="Filtro del gate" />
  {/if}
  <KeyFilter {id} block="gate" what="el gate" />
</div>

<style>
  .gate {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 560px;
    min-width: 0;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
</style>
