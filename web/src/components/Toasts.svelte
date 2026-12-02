<script lang="ts">
  import { fly } from 'svelte/transition';
  import { toasts, dismissToast } from '../lib/stores';
  import Icon from './Icon.svelte';
</script>

<div class="toasts" aria-live="polite">
  {#each $toasts as t (t.id)}
    <div class="toast {t.kind}" role={t.kind === 'error' ? 'alert' : 'status'} transition:fly={{ y: 12, duration: 180 }}>
      <span class="glyph"><Icon name={t.kind === 'error' ? 'alert' : t.kind === 'success' ? 'check' : 'spark'} size={15} /></span>
      <span class="msg">{t.message}</span>
      <button class="close" on:click={() => dismissToast(t.id)} aria-label="Dismiss"><Icon name="x" size={13} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 18px;
    bottom: 18px;
    z-index: 100;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: min(420px, calc(100vw - 36px));
  }
  .toast {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 10px 10px 10px 12px;
    background: var(--panel-2);
    border: 1px solid var(--border-strong);
    border-left: 3px solid var(--info);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    font-size: 13px;
  }
  .toast.error {
    border-left-color: var(--err);
  }
  .toast.success {
    border-left-color: var(--ok);
  }
  .glyph {
    margin-top: 2px;
    color: var(--info);
  }
  .error .glyph {
    color: var(--err);
  }
  .success .glyph {
    color: var(--ok);
  }
  .msg {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .close {
    border: none;
    background: none;
    padding: 3px;
    color: var(--text-3);
    cursor: pointer;
    border-radius: 4px;
  }
  .close:hover {
    color: var(--text);
    background: var(--panel-3);
  }
</style>
