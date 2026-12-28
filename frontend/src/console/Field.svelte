<!-- A labelled text field with the message about it. With `lines` it takes more than one line. -->
<script lang="ts">
  interface Props {
    id: string;
    text: string;
    value: string;
    maxlength: number;
    problem: string | undefined;
    oninput: () => void;
    type?: 'text' | 'url';
    lines?: number;
    help?: string;
    wholeRow?: boolean;
  }

  let {
    id,
    text,
    value = $bindable(),
    problem,
    type = 'text',
    lines,
    help,
    wholeRow = false,
    ...rest
  }: Props = $props();

  let described = $derived({
    'aria-invalid': problem !== undefined,
    'aria-describedby': (problem ?? help) && `${id}-note`,
  });
</script>

<div class={{ 'whole-row': wholeRow }}>
  <label class="field-label" for={id}>{text}</label>
  {#if lines}
    <textarea class="field-input" {id} rows={lines} {...described} bind:value {...rest}></textarea>
  {:else}
    <input class="field-input" {id} {type} autocomplete="off" {...described} bind:value {...rest} />
  {/if}
  {#if problem}
    <p class="field-problem" id="{id}-note">{problem}</p>
  {:else if help}
    <p class="field-help" id="{id}-note">{help}</p>
  {/if}
</div>
