<!-- List view: a card beside its socket. Without a symbol it is the place for a new card. -->
<script lang="ts">
  import type { Art, Lead, SymbolArt } from '../../shared/types';
  import Card from './Card.svelte';

  interface Props {
    art: Art;
    symbol?: SymbolArt | undefined;
    /** On a phone the wire goes up to the name, or to the small text under it. */
    smallText?: boolean;
  }

  let { art, symbol, smallText = false }: Props = $props();
</script>

{#snippet lead(side: string, { wire, node }: Lead)}
  <g class={side}>
    <path class="lead" d={wire} />
    <path class="node" d={node} />
  </g>
{/snippet}

<svg class="card-art" aria-hidden="true" viewBox={art.card.view_box}>
  {#if symbol}
    <Card {art} {symbol} />
  {:else}
    <g class="card">
      <path class="ghost" d={art.card.face} />
      <path class="glyph" d={art.plus.shape} transform={art.plus.placement} />
    </g>
  {/if}
  <g class="socket">
    <path class="socket-side" d={art.socket.side} />
    <path class="socket-top" d={art.socket.top} />
  </g>
  <g class="socket">
    {@render lead('lead-side', art.socket.lead_side)}
    {@render lead('lead-top', smallText ? art.socket.lead_top : art.socket.lead_top_long)}
  </g>
</svg>
