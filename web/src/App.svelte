<script lang="ts">
  import { route } from './lib/stores';
  import Challenge from './components/Challenge.svelte';
  import Home from './components/Home.svelte';
  import Toasts from './components/Toasts.svelte';
</script>

{#if $route.name === 'home'}
  <Home />
{:else if $route.name === 'challenge'}
  {#key $route.id}
    <Challenge id={$route.id} />
  {/key}
{:else}
  <div class="center-state">
    <h2>Nothing here</h2>
    <p>That page doesn’t exist.</p>
    <a class="btn" href="#/">Back to the level map</a>
  </div>
{/if}

<Toasts />
