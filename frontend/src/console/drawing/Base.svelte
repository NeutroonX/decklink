<!-- The base, and the cards that lie on it from the bottom up. -->
<script lang="ts">
  import type { Art, SymbolName } from '../../shared/types';
  import Card from './Card.svelte';

  let { art, stack = [] }: { art: Art; stack?: readonly SymbolName[] } = $props();

  let base = $derived(art.base);
  let lying = $derived(base.step * stack.length);
</script>

<div class="base" aria-hidden="true">
  <svg viewBox="{base.left} {-(base.rise + lying)} {base.width} {base.height + lying}">
    <path class="side" d={base.side} />
    <path class="face" d={base.face} />
    <g transform={base.word_placement}><path class="base-word" d={art.wordmark.shape} /></g>
    {#each stack as name, index (index)}
      <g transform="translate(0 {-base.step * (index + 1)})">
        <Card {art} symbol={art.symbols[name]} />
      </g>
    {/each}
  </svg>
</div>
