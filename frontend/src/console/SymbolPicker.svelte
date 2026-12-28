<script lang="ts">
  import { SYMBOLS, type Art, type SymbolName } from '../shared/types';

  interface Props {
    /** Also the name of the group, of which a page can have more than one. */
    id: string;
    art: Art;
    picked: SymbolName;
    problem: string | undefined;
    onpick: (symbol: SymbolName) => void;
  }

  let { id, art, picked, problem, onpick }: Props = $props();
</script>

<fieldset class="whole-row" aria-describedby={problem && `${id}-problem`}>
  <legend class="field-label">Symbol</legend>
  <div class="symbols">
    {#each SYMBOLS as name (name)}
      {const { label, shape } = $derived(art.symbols[name])}
      <label class="symbol" title={label}>
        <input
          type="radio"
          name={id}
          value={name}
          aria-label={label}
          checked={name === picked}
          onchange={() => onpick(name)}
        />
        <svg viewBox="0 0 96 96" aria-hidden="true"><path d={shape} fill-rule="evenodd" /></svg>
      </label>
    {/each}
  </div>
  {#if problem}<p class="field-problem" id="{id}-problem">{problem}</p>{/if}
</fieldset>
