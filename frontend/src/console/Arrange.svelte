<!-- The deck as its owner sees it: cards can be moved, resized and opened for editing. -->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { phoneRows, sizeOfPlaceForNew } from '../shared/layout';
  import { countVisits } from '../shared/api';
  import type { ArrangeData, Link, View } from '../shared/types';
  import { countText, visitsText } from '../shared/visits';
  import { Carry } from './carry.svelte';
  import Controls from './Controls.svelte';
  import { Deck } from './deck.svelte';
  import Base from './drawing/Base.svelte';
  import CardFromAbove from './drawing/CardFromAbove.svelte';
  import FlatCard from './drawing/FlatCard.svelte';
  import Icon from './drawing/Icon.svelte';
  import { glide, reveal } from './motion';
  import PlaceForNew from './PlaceForNew.svelte';

  let { view: shown, links, art }: ArrangeData = $props();

  const deck = new Deck(...untrack(() => [links, shown] as const));
  const carry = new Carry(deck);
  const visits = countVisits();

  const views: { name: View; text: string }[] = [
    { name: 'list', text: 'List' },
    { name: 'grid', text: 'Grid' },
  ];
  let view = $derived(deck.view);
  let rows = $derived(phoneRows(deck.links));

  const steps: Partial<Record<string, 1 | -1>> = {
    ArrowUp: -1,
    ArrowLeft: -1,
    ArrowDown: 1,
    ArrowRight: 1,
  };

  // A card that changes places leaves the page for a moment, and the focus with it.
  $effect.pre(() => {
    void deck.links;
    const focused = document.activeElement;
    void tick().then(() => {
      const { heldId } = deck;
      if (focused instanceof HTMLElement) focused.focus({ preventScroll: true });
      // Dots that only get their focus back do not pick their card.
      deck.heldId = heldId;
      const card = document.querySelector<HTMLElement>('.slot.held:not(.carried)');
      if (card) reveal(card);
    });
  });

  function pressKey(event: KeyboardEvent, { id }: Link) {
    const step = steps[event.key];
    if (!step || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    deck.step(id, step);
  }

  let leaving = $state(false);

  /** The next page shows the deck as the server has it, so it waits until everything is saved. */
  function leave(event: MouseEvent) {
    const control = (event.target as Element).closest<HTMLElement>('a, form button');
    const saving = control && deck.saves.finish();
    // With one of these keys the page opens somewhere else, and this one stays.
    if (!saving || event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    leaving = true;
    void saving.then((saved) => {
      leaving = false;
      if (saved) control.click();
    });
  }

  /** The back button can bring this page back as it was left, but the deck may have changed since. */
  function comeBack(event: PageTransitionEvent) {
    if (event.persisted) location.reload();
  }
</script>

<svelte:window
  onclick={leave}
  onpageshow={comeBack}
  onbeforeunload={() => deck.saves.flush()}
  onpagehide={() => deck.saves.flush()}
/>

{#snippet handle(link: Link)}
  <button
    class="grip"
    type="button"
    aria-label="Move {link.name}"
    onfocus={() => (deck.heldId = link.id)}
    onkeydown={(event) => pressKey(event, link)}
  >
    <Icon icon={art.icons.dots} size={24} weight={12} />
  </button>
  <span class="name">{link.name}</span>
  <span class="visits">{visitsText(link)}</span>
  {#if link.id === deck.heldId}<Controls {art} {view} {deck} {link} />{/if}
{/snippet}

{#snippet logOut()}
  <form method="post" action="/console/logout"><button class="tool">Log out</button></form>
{/snippet}

<div class="page">
  <header class="header arrange">
    <div>
      <h1 class="title">Arrange <span class="wide-only">your deck</span></h1>
      <p class="tagline">
        <span class="for-mouse">Drag a card to move it. Select one to edit it.</span>
        <span class="for-finger">Drag the dots to move a card. Tap it to edit.</span>
        Visitors see the view you pick.
      </p>
      <p class="counts">
        {#await visits then { today, all }}
          <span><strong>Today</strong> {countText(today)}</span>
          <span><strong>All time</strong> {countText(all)}</span>
        {:catch}
          The visits could not be loaded.
        {/await}
      </p>
    </div>
    <nav class="toolbar" aria-label="View for visitors">
      {#each views as { name, text } (name)}
        <button
          class="tool"
          type="button"
          aria-label="{text} view"
          aria-pressed={view === name}
          onclick={() => deck.show(name)}
        >
          <Icon icon={art.icons[name]} />
          <span class="wide-only">{text}</span>
        </button>
      {/each}
      <a class="tool" href="/console/page" aria-label="Edit page">
        <Icon icon={{ line: '', solid: art.symbols.pen.shape }} />
        <span class="wide-only">Edit page</span>
      </a>
      <a class="button small" href="/">Done</a>
    </nav>
  </header>

  <main
    class={['arranging', view]}
    onpointerdown={carry.down}
    onpointermove={carry.move}
    onpointerup={carry.up}
    onpointercancel={carry.up}
  >
    {#each deck.links as link, index (link.id)}
      {const carried = $derived(link.id === carry.id)}
      <div
        class={['slot', { held: link.id === deck.heldId, off: link.hidden, carried }]}
        data-id={link.id}
        data-size={link.size}
        data-row={rows[index] ? '' : undefined}
        style:--length={[...link.name].length}
        style:--order={10 + deck.links.length - index}
        style:translate={carried ? `${carry.offset.x}px ${carry.offset.y}px` : undefined}
        animate:glide={carried}
      >
        {#if view === 'list'}
          {@render handle(link)}
          <span class="wire" aria-hidden="true"></span>
          <CardFromAbove {art} symbol={art.symbols[link.symbol]} />
        {:else}
          <FlatCard {art} symbol={art.symbols[link.symbol]} />
          <div class="caption">{@render handle(link)}</div>
        {/if}
      </div>
    {/each}
    <PlaceForNew {art} {view} size={sizeOfPlaceForNew(deck.links)} />
    {#if view === 'list'}<Base {art} />{/if}
  </main>
  <footer class="console-foot">{@render logOut()}</footer>

  <div class="held-bar">
    {#if deck.held}
      <span class="held-name">{deck.held.name}</span>
      <Controls {art} {view} {deck} link={deck.held} />
    {:else}
      <span>Select a card to edit it</span>
      {@render logOut()}
    {/if}
  </div>
  <p class="news" aria-live="polite">{deck.news}</p>
  {#if deck.problem}
    <p class="notice" role="alert">{deck.problem}</p>
  {:else if leaving}
    <p class="notice late" role="status">Saving</p>
  {/if}
</div>
