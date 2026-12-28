<script lang="ts">
  import { settingCookie } from '../shared/cookies';
  import type { IconArt, Theme } from '../shared/types';
  import Icon from './drawing/Icon.svelte';

  let { icon }: { icon: IconArt } = $props();

  const page = document.documentElement;
  let theme = $state<Theme>(page.dataset.theme === 'black' ? 'black' : 'white');
  let other = $derived<Theme>(theme === 'black' ? 'white' : 'black');

  function change() {
    theme = other;
    page.dataset.theme = theme;
    document.cookie = settingCookie('theme', theme);
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute('content', getComputedStyle(page).getPropertyValue('--paper'));
  }
</script>

<button class="tool wide-only" type="button" aria-label="Switch to {other}" onclick={change}>
  <Icon {icon} />
</button>
