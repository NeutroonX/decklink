<!-- One card with a form: for a new link, or for changing, hiding and removing one. -->
<script lang="ts">
  import { tick } from 'svelte';
  import { ApiError, createLink, deleteLink, updateLink, type FieldProblems } from '../shared/api';
  import { guessSymbol } from '../shared/symbols';
  import type { EditorData, Link, SymbolName } from '../shared/types';
  import Base from './drawing/Base.svelte';
  import CardFromAbove from './drawing/CardFromAbove.svelte';
  import Field from './Field.svelte';
  import SymbolPicker from './SymbolPicker.svelte';
  import ThemeSwitch from './ThemeSwitch.svelte';

  let { link, stack, art }: EditorData = $props();

  let name = $derived(link?.name ?? '');
  let url = $derived(link?.url ?? '');
  let label = $derived(link?.label ?? '');
  let picked = $derived(link?.symbol);
  let symbol = $derived<SymbolName>(picked ?? guessSymbol(url) ?? 'globe');

  let problems = $state<FieldProblems>({});
  let failure = $state('');
  let sending = $state(false);
  let asking = $state(false);
  /** The card is plugged in: one on the deck while visitors see it, a new one while it is sent. */
  let live = $derived(link ? !link.hidden && !asking : sending);

  let form = $state<HTMLFormElement>();
  let removeButton = $state<HTMLButtonElement>();

  const focus = (element: HTMLElement) => element.focus();

  /** Why it did not work, when it is not about a field. */
  function reason(error: unknown): string {
    switch (error instanceof ApiError && error.status) {
      case 401:
        return 'You are logged out. Log in from another window, then try again here.';
      case 404:
        return 'This link was removed in another window.';
      default:
        return 'That did not work. Try again in a moment.';
    }
  }

  /** Sends one request at a time. Then it goes back to the deck, or shows what is wrong. */
  async function send(request: () => Promise<void>) {
    if (sending) return;
    const control = document.activeElement;
    sending = true;
    failure = '';
    problems = {};
    try {
      await request();
      // The buttons stay disabled until the page has gone, so nothing is sent twice.
      location.replace('/console');
    } catch (error) {
      sending = false;
      if (error instanceof ApiError) problems = error.fields;
      if (Object.keys(problems).length === 0) failure = reason(error);
      await tick();
      const field = form?.querySelector<HTMLElement>('[aria-invalid="true"]') ?? control;
      if (field instanceof HTMLElement) field.focus();
    }
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    const fields = { name, url, label, symbol };
    void send(() => (link ? updateLink(link.id, fields) : createLink(fields)));
  }

  /** Hides or shows the card, and saves what was typed as well so that nothing is lost. */
  function toggle({ id, hidden }: Link) {
    void send(() => updateLink(id, { name, url, label, symbol, hidden: !hidden }));
  }

  async function keep() {
    asking = false;
    await tick();
    removeButton?.focus();
  }

  /** What is on its way cannot be called back, so the owner stays to see how it ends. */
  function cancel(event: MouseEvent) {
    if (sending) event.preventDefault();
  }
</script>

<svelte:window onkeydown={(event) => asking && !sending && event.key === 'Escape' && keep()} />

<div class="page">
  <header class="header">
    <div>
      <h1 class="title">{link ? 'Edit link' : 'Add a link'}</h1>
      <p class="tagline">
        {link ? 'Your changes show on the card.' : 'Fill in the card, then plug it in.'}
      </p>
    </div>
    <nav class="toolbar">
      <a class="tool" href="/console" aria-disabled={sending} onclick={cancel}>Cancel</a>
      <ThemeSwitch icon={art.icons.theme} />
    </nav>
  </header>

  <main class="list solo editor">
    <form class={{ plugs: !link }} novalidate onsubmit={save} bind:this={form}>
      <div class={['slot', { live, off: link?.hidden }]} style:--length={[...name].length}>
        <label class="field-label" for="name">Name</label>
        <input
          class="name name-input"
          id="name"
          maxlength="24"
          size={name.length || 4}
          autocomplete="off"
          spellcheck="false"
          placeholder="Name"
          aria-invalid={problems.name !== undefined}
          aria-describedby={problems.name && 'name-problem'}
          bind:value={name}
          oninput={() => delete problems.name}
          {@attach !link && focus}
        /><span class="caret" aria-hidden="true"></span>
        {#if problems.name}
          <p class="label field-problem" id="name-problem">{problems.name}</p>
        {:else}
          <span class="label phone-only">{label}</span>
        {/if}
        <span class="wire" aria-hidden="true"></span>
        <CardFromAbove
          {art}
          symbol={art.symbols[symbol]}
          smallText={Boolean(problems.name || label)}
        />
      </div>

      <div class="fields">
        <Field
          id="url"
          text="Address"
          type="url"
          maxlength={2048}
          bind:value={url}
          problem={problems.url}
          oninput={() => delete problems.url}
        />
        <Field
          id="label"
          text="Small text"
          maxlength={24}
          bind:value={label}
          problem={problems.label}
          oninput={() => delete problems.label}
        />
        <SymbolPicker
          {art}
          picked={symbol}
          problem={problems.symbol}
          onpick={(name) => {
            picked = name;
            delete problems.symbol;
          }}
        />
      </div>

      <div class="actions">
        {#if link && asking}
          <button
            class="button"
            type="button"
            disabled={sending}
            onclick={() => send(() => deleteLink(link.id))}
            {@attach focus}
          >
            Remove for good
          </button>
          <button class="tool" type="button" disabled={sending} onclick={keep}>Keep it</button>
        {:else}
          <button class="button" disabled={sending}>{link ? 'Save' : 'Add to deck'}</button>
          {#if link}
            <button class="tool" type="button" disabled={sending} onclick={() => toggle(link)}>
              {link.hidden ? 'Show' : 'Hide'}
            </button>
            <button
              class="tool"
              type="button"
              disabled={sending}
              onclick={() => (asking = true)}
              bind:this={removeButton}
            >
              Remove
            </button>
          {/if}
        {/if}
      </div>
      {#if failure}
        <p class="note problem" role="alert">{failure}</p>
      {:else if sending}
        <p class="note late" role="status">Saving</p>
      {/if}
    </form>
    <div class="wide-only"><Base {art} {stack} /></div>
  </main>
</div>
