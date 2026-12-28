<!-- Grid view: a card from the front. It stretches between the bus and the symbol. -->
<script lang="ts">
  import type { Art, SymbolArt } from '../../shared/types';
  import SymbolDrawing from './SymbolDrawing.svelte';

  let { art, symbol }: { art: Art; symbol: SymbolArt } = $props();
</script>

<span class="flat" style:--reach={symbol.reach}>
  <svg class="flat-bus" aria-hidden="true" viewBox={art.flat.view_box}>
    <path class="etch" d={art.flat.bus} />
  </svg>
  <svg class="flat-tracks" aria-hidden="true">
    {#each art.flat.tracks as { start, level } (start)}
      <rect style:--start={start} style:--level={level} />
    {/each}
  </svg>
  <svg class="flat-symbol" aria-hidden="true" viewBox={art.flat.view_box}>
    <SymbolDrawing {art} {symbol} />
  </svg>
  <svg class="flat-tab" aria-hidden="true" viewBox={art.flat.tab.view_box}>
    <path class="tab-side" d={art.flat.tab.side} />
    <path class="tab-face" d={art.flat.tab.face} />
    <path class="tab-edge" d={art.flat.tab.edge} />
    <path class="glyph" d={art.card.pins} />
  </svg>
</span>
