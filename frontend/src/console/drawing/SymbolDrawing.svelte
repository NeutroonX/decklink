<!-- What tells two cards apart, the same from above and from the front. -->
<script lang="ts">
  import type { Art, SymbolArt } from '../../shared/types';

  let { art, symbol }: { art: Art; symbol: SymbolArt } = $props();
</script>

<path class="etch" d={symbol.etching} />
{#if symbol.vias}<path class="via" d={symbol.vias} />{/if}
<path class="light" d={art.card.light} />
<path class="glyph" d={symbol.shape} fill-rule="evenodd" transform={art.card.placement} />
