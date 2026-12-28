<!-- Everything around the links: the words, the hero cards and the theme, saved together. -->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { changePage } from '../shared/api';
  import { moved } from '../shared/order';
  import type { PageData } from '../shared/types';
  import Field from './Field.svelte';
  import { Form } from './form.svelte';
  import { HeroDraft } from './hero.svelte';
  import HeroFields from './HeroFields.svelte';

  const MOST_CARDS = 8;

  const themes = [
    { name: 'white', text: 'White' },
    { name: 'black', text: 'Black' },
  ] as const;

  let { page, art }: PageData = $props();

  const words = $state(untrack(() => ({ ...page })));
  let cards = $state.raw(untrack(() => page.hero.map((card) => new HeroDraft(art, card))));

  const form = new Form();
  let problems = $derived(form.problems);
  let isSaved = $state(false);

  // The screen shows the theme that is picked, before it is saved.
  $effect(() => {
    const root = document.documentElement;
    root.dataset.theme = words.theme;
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute('content', getComputedStyle(root).getPropertyValue('--paper'));
  });

  const settle = (field: string) => () => delete problems[field];

  function save(event: SubmitEvent) {
    event.preventDefault();
    const changes = { ...words, hero: cards.map(({ fields }) => fields) };
    void form.send(
      () => changePage(changes),
      () => {
        form.sending = false;
        isSaved = true;
      },
    );
  }

  /** The problems are noted under the number of a card, which now may be another one. */
  function arrange(next: readonly HeroDraft[]) {
    cards = [...next];
    form.problems = {};
    isSaved = false;
  }

  async function add() {
    arrange([...cards, new HeroDraft(art)]);
    await tick();
    document.getElementById(`hero.${cards.length - 1}.url`)?.focus();
  }
</script>

<div class="page">
  <header class="header">
    <div>
      <h1 class="title">Edit page</h1>
      <p class="tagline">The words, the cards and the colours around your links.</p>
    </div>
    <nav class="toolbar">
      <a class="tool" href="/console">Back</a>
    </nav>
  </header>

  <main class="page-editor">
    <form novalidate onsubmit={save} oninput={() => (isSaved = false)} bind:this={form.element}>
      <section>
        <h2>Header</h2>
        <div class="fields">
          <Field
            id="handle"
            text="Name"
            maxlength={32}
            bind:value={words.handle}
            problem={problems['handle']}
            oninput={settle('handle')}
          />
          <Field
            id="badge"
            text="Badge in dots"
            maxlength={16}
            bind:value={words.badge}
            problem={problems['badge']}
            oninput={settle('badge')}
          />
          <Field
            id="tagline"
            text="Line under the name"
            maxlength={80}
            wholeRow
            bind:value={words.tagline}
            problem={problems['tagline']}
            oninput={settle('tagline')}
          />
        </div>
      </section>

      <section>
        <h2>Intro</h2>
        <div class="fields">
          <Field
            id="intro_title"
            text="Title"
            maxlength={40}
            wholeRow
            bind:value={words.intro_title}
            problem={problems['intro_title']}
            oninput={settle('intro_title')}
          />
          <Field
            id="intro_text"
            text="Text"
            lines={3}
            maxlength={280}
            wholeRow
            bind:value={words.intro_text}
            problem={problems['intro_text']}
            oninput={settle('intro_text')}
          />
        </div>
      </section>

      <section>
        <h2>Hero cards</h2>
        <div>
          {#each cards as card, index (card)}
            <HeroFields
              {art}
              {card}
              {index}
              count={cards.length}
              {problems}
              onmove={(by) => arrange(moved(cards, index, index + by))}
              onremove={() => arrange(cards.filter((other) => other !== card))}
            />
          {/each}
          {#if cards.length < MOST_CARDS}
            <button class="tool add-hero" type="button" onclick={add}>
              {cards.length ? 'Add another card' : 'Add a card'}
            </button>
          {/if}
          <p class="field-help">
            Your latest post, review or article. Two or more cards change by themselves.
          </p>
        </div>
      </section>

      <section>
        <h2>Footer</h2>
        <div class="fields">
          <Field
            id="note"
            text="Note"
            lines={3}
            maxlength={240}
            wholeRow
            help="What stands before // is set in dots."
            bind:value={words.note}
            problem={problems['note']}
            oninput={settle('note')}
          />
        </div>
      </section>

      <section>
        <h2 id="theme">Theme</h2>
        <div class="choices" role="radiogroup" aria-labelledby="theme">
          {#each themes as { name, text } (name)}
            <label>
              <input type="radio" name="theme" value={name} bind:group={words.theme} />
              {text}
            </label>
          {/each}
        </div>
      </section>

      <div class="save-bar">
        <button class="button" disabled={form.sending}>Save</button>
        {#if form.failure}
          <p class="problem" role="alert">{form.failure}</p>
        {:else if form.sending}
          <p class="late" role="status">Saving</p>
        {:else if isSaved}
          <p role="status">Saved. <a href="/">See the page</a></p>
        {/if}
      </div>
    </form>
  </main>
</div>
