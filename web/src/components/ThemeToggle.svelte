<script lang="ts">
  import { theme, toggleTheme } from '../lib/stores';
  import Icon from './Icon.svelte';
  $: next = $theme === 'dark' ? 'light' : 'dark';
</script>

<button class="btn ghost icon" on:click={toggleTheme} title="Switch to {next} theme" aria-label="Switch to {next} theme">
  <Icon name={$theme === 'dark' ? 'sun' : 'moon'} />
</button>
