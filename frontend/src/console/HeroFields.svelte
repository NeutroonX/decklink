<!-- The fields of one hero card, folded up under its title. -->
<script lang="ts">
  import type { FieldProblems } from '../shared/api';
  import type { Art } from '../shared/types';
  import Icon from './drawing/Icon.svelte';
  import Field from './Field.svelte';
  import type { HeroDraft } from './hero.svelte';
  import SymbolPicker from './SymbolPicker.svelte';

  interface Props {
    art: Art;
    card: HeroDraft;
    index: number;
    count: number;
    problems: FieldProblems;
    onmove: (by: 1 | -1) => void;
    onremove: () => void;
  }

  let { art, card, index, count, problems, onmove, onremove }: Props = $props();

  let id = $derived(`hero.${index}`);
  let title = $derived(card.title || 'New card');
  /** A card with a problem opens, or nobody would find it. */
  let isWrong = $derived(Object.keys(problems).some((name) => name.startsWith(`${id}.`)));

  const settle = (field: string) => () => delete problems[`${id}.${field}`];
</script>

<details class="hero-fields" open={isWrong || card.isNew}>
  <summary>
    <span class="hero-number">{index + 1}</span>
    <span class="hero-name">{title}</span>
  </summary>
  <div class="fields">
    <Field
      id="{id}.url"
      text="Address"
      type="url"
      maxlength={2048}
      bind:value={card.url}
      problem={problems[`${id}.url`]}
      oninput={settle('url')}
    />
    <Field
      id="{id}.action"
      text="Button text"
      maxlength={32}
      bind:value={() => card.action, (typed) => (card.typedAction = typed)}
      problem={problems[`${id}.action`]}
      oninput={settle('action')}
    />
    <Field
      id="{id}.title"
      text="Title"
      maxlength={60}
      bind:value={card.title}
      problem={problems[`${id}.title`]}
      oninput={settle('title')}
    />
    <Field
      id="{id}.label"
      text="Label in dots"
      maxlength={20}
      bind:value={card.label}
      problem={problems[`${id}.label`]}
      oninput={settle('label')}
    />
    <Field
      id="{id}.text"
      text="Text"
      maxlength={120}
      wholeRow
      bind:value={card.text}
      problem={problems[`${id}.text`]}
      oninput={settle('text')}
    />
    <SymbolPicker
      id="{id}.symbol"
      {art}
      picked={card.symbol}
      problem={problems[`${id}.symbol`]}
      onpick={(name) => {
        card.picked = name;
        settle('symbol')();
      }}
    />
  </div>
  <div class="hero-tools">
    <button
      class="tool"
      type="button"
      aria-label="Move {title} earlier"
      disabled={index === 0}
      onclick={() => onmove(-1)}
    >
      <Icon icon={art.icons.back} size={18} weight={11} turned />
    </button>
    <button
      class="tool"
      type="button"
      aria-label="Move {title} later"
      disabled={index === count - 1}
      onclick={() => onmove(1)}
    >
      <Icon icon={art.icons.next} size={18} weight={11} turned />
    </button>
    <button class="tool" type="button" aria-label="Remove {title}" onclick={onremove}>
      Remove
    </button>
  </div>
</details>
