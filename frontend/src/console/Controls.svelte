<!-- What the owner can do with the picked card. -->
<script lang="ts">
  import type { Art, IconArt, Link, Size, View } from '../shared/types';
  import type { Deck } from './deck.svelte';
  import Icon from './drawing/Icon.svelte';

  let { art, view, deck, link }: { art: Art; view: View; deck: Deck; link: Link } = $props();

  const sizes: Record<Size, string> = { small: 'Small', wide: 'Wide', full: 'Full' };
  let index = $derived(deck.indexOf(link.id));
</script>

{#snippet move(where: string, by: 1 | -1, icon: IconArt)}
  <button
    class="tool"
    type="button"
    aria-label="Move {link.name} {where}"
    aria-disabled={!deck.links[index + by]}
    onclick={() => deck.step(link.id, by)}
  >
    <Icon {icon} size={18} weight={11} turned={view === 'list'} />
  </button>
{/snippet}

<span class="controls">
  {@render move('earlier', -1, art.icons.back)}
  {@render move('later', 1, art.icons.next)}
  {#if view === 'grid'}
    <button
      class="tool"
      type="button"
      aria-label="{sizes[link.size]}, change width of {link.name}"
      onclick={() => deck.resize(link)}
    >
      {sizes[link.size]}
    </button>
  {/if}
  <a class="tool" href="/console/links/{link.id}/edit" aria-label="Edit {link.name}">Edit</a>
</span>
