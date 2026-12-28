<!-- One card from above, without its socket. -->
<script lang="ts">
  import type { Art, SymbolArt } from '../../shared/types';
  import SymbolDrawing from './SymbolDrawing.svelte';

  let { art, symbol }: { art: Art; symbol: SymbolArt } = $props();
</script>

<g class="card">
  <path class="side" d={art.card.side} />
  <path class="face" d={art.card.face} />
  <g transform={art.card.projection}>
    <path class="etch" d={symbol.bus} />
    <path class="glyph" d={art.card.pins} />
    <SymbolDrawing {art} {symbol} />
  </g>
</g>
