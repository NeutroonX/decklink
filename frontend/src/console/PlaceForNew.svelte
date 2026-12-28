<!-- The empty place at the end of the deck. -->
<script lang="ts">
  import type { Art, Size, View } from '../shared/types';
  import CardFromAbove from './drawing/CardFromAbove.svelte';
  import Icon from './drawing/Icon.svelte';

  let { art, view, size }: { art: Art; view: View; size: Size } = $props();
</script>

<a class="slot add" href="/console/links/new" data-size={size} data-row style:--order="9">
  {#if view === 'list'}
    <span class="add-mark"><Icon icon={art.icons.plus} size={24} weight={12} /></span>
    <span class="name">Add a link</span>
    <span class="wire" aria-hidden="true"></span>
    <CardFromAbove {art} />
  {:else}
    <span class="flat">
      <svg aria-hidden="true" viewBox="0 0 96 96"><path d={art.plus.shape} /></svg>
    </span>
    <span class="caption"><span class="name">Add a link</span></span>
  {/if}
</a>
