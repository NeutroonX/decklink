<!-- A labelled text field with the message about it. -->
<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  interface Props extends HTMLInputAttributes {
    id: string;
    text: string;
    value: string;
    problem: string | undefined;
  }

  let { id, text, value = $bindable(), problem, ...rest }: Props = $props();
</script>

<div>
  <label class="field-label" for={id}>{text}</label>
  <input
    class="field-input"
    {id}
    autocomplete="off"
    aria-invalid={problem !== undefined}
    aria-describedby={problem && `${id}-problem`}
    bind:value
    {...rest}
  />
  {#if problem}<p class="field-problem" id="{id}-problem">{problem}</p>{/if}
</div>
