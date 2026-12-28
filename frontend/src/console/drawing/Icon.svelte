<script lang="ts">
  import type { IconArt } from '../../shared/types';

  interface Props {
    icon: IconArt;
    size?: number;
    weight?: number;
    /** A quarter turn to the right, for arrows that point left and right. */
    turned?: boolean;
  }

  let { icon, size = 20, weight = 10, turned = false }: Props = $props();
</script>

<svg
  class={['icon', { turned }]}
  aria-hidden="true"
  width={size}
  height={size}
  viewBox="0 0 96 96"
  stroke-width={weight}
>
  {#if icon.line}<path d={icon.line} />{/if}
  {#if icon.solid}<path d={icon.solid} fill="currentColor" stroke="none" />{/if}
</svg>
