<script lang="ts">
  // Specs 024 y 026: compresor de una entrada, un bus o el principal.
  import { onMount } from "svelte";
  import {
    COMP_DETECTORS,
    COMP_ENVELOPES,
    COMP_MODES,
    COMP_RATIOS,
    keyStrip,
    type Compressor,
  } from "../dynamics";
  import { params } from "../stores/params.svelte";
  import { stripTitle } from "../strips";
  import type { ChannelState } from "../types";
  import CompCurve from "./CompCurve.svelte";
  import KeyFilter from "./KeyFilter.svelte";
  import LevelHistory from "./LevelHistory.svelte";
  import ParamSelect from "./ParamSelect.svelte";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";

  let { channel }: { channel: ChannelState } = $props();
  const id = $derived(channel.id);

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  onMount(() => params.load(channel.id, "comp"));

  function value(param: string): number | undefined {
    return params.get(id, `comp.${param}`)?.value;
  }

  const heard = $derived(keyStrip(id, value("key") ?? 0));
  const threshold = $derived(value("threshold"));
  const auto = $derived(!!value("auto"));
  const comp = $derived<Compressor>({
    expander: value("mode") === 1,
    threshold: threshold ?? 0,
    ratio: COMP_RATIOS[value("ratio") ?? 0],
    knee: value("knee") ?? 0,
    makeup: value("makeup") ?? 0,
    mix: (value("mix") ?? 100) / 100,
  });
</script>

<div class="card comp">
  <div class="title">
    <h2>Compresor</h2>
    <ParamSwitch {id} param="comp.on" label="Compresor" brief />
  </div>
  <ParamSelect {id} param="comp.mode" label="Modo" options={COMP_MODES} segmented />
  <div class="graphs">
    <CompCurve {comp} strip={heard} />
    <LevelHistory
      strip={heard}
      {threshold}
    {id}
    by="comp"
      label={`Nivel de ${stripTitle(heard)} en los últimos segundos y umbral`}
    />
  </div>
  <ParamSlider {id} param="comp.threshold" label="Umbral" unit="dB" />
  <ParamSelect
    {id}
    param="comp.ratio"
    label="Ratio"
    options={COMP_RATIOS.map((ratio) => `${ratio}:1`)}
  />
  <ParamSlider {id} param="comp.knee" label="Knee" unit="" />
  <ParamSlider {id} param="comp.makeup" label="Ganancia" unit="+dB" />
  <ParamSwitch {id} param="comp.auto" label="Tiempos automáticos" on="sí" off="no" />
  <ParamSlider {id} param="comp.attack" label="Ataque" unit="ms" disabled={auto} />
  <ParamSlider {id} param="comp.hold" label="Hold" unit="ms" disabled={auto} />
  <ParamSlider {id} param="comp.release" label="Release" unit="ms" disabled={auto} />
  <ParamSlider {id} param="comp.mix" label="Mezcla" unit="%" home={1} />
  <div class="pair">
    <ParamSelect {id} param="comp.detector" label="Detector" options={COMP_DETECTORS} />
    <ParamSelect {id} param="comp.envelope" label="Forma" options={COMP_ENVELOPES} />
  </div>
  <KeyFilter {id} block="comp" what="el compresor" />
</div>

<style>
  .comp {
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
  .graphs {
    display: flex;
    gap: 8px;
  }
  .graphs > :global(.history) {
    flex: 1;
    min-width: 0;
    height: 160px;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
</style>
