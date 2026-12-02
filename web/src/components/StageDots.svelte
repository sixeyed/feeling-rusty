<script lang="ts">
  import type { Status } from '../lib/types';

  export let total: number;
  export let done: number;
  export let status: Status = 'new';
</script>

{#if total > 0}
  <span class="dots" role="img" aria-label="{done} of {total} stages done">
    {#each Array(total) as _, i}
      <span class="dot" class:done={i < done} class:core={i === 0} class:live={i === done && status !== 'new'}></span>
    {/each}
  </span>
{/if}

<style>
  .dots {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    border: 1.5px solid var(--border-strong);
    transition: background 0.2s var(--ease);
  }
  .dot.core {
    width: 9px;
    height: 9px;
  }
  .dot.live {
    border-color: var(--accent);
  }
  .dot.done {
    background: var(--ok);
    border-color: var(--ok);
  }
</style>
