<script lang="ts">
  import { onMount } from 'svelte';
  import { loadSetting, saveSetting } from '../lib/stores';

  /** 'h' = panes side by side, 'v' = stacked. */
  export let dir: 'h' | 'v' = 'h';
  /** Size of the first pane as a percentage of the container. */
  export let initial = 50;
  /** Minimum size of each pane in px. */
  export let minA = 160;
  export let minB = 160;
  /** localStorage key; sizes persist per key. */
  export let storageKey: string;
  export let label = 'Resize panels';
  /** Hide one pane; the other fills the space and the handle goes away. */
  export let hide: 'a' | 'b' | null = null;

  let container: HTMLDivElement;
  let pct = clampPct(loadSetting<number>(`split.${storageKey}`, initial));
  let dragging = false;

  function clampPct(v: number): number {
    return typeof v === 'number' && isFinite(v) ? Math.min(92, Math.max(8, v)) : initial;
  }

  function total(): number {
    if (!container) return 0;
    const r = container.getBoundingClientRect();
    return dir === 'h' ? r.width : r.height;
  }

  function constrain(v: number): number {
    const t = total();
    if (t <= 0) return clampPct(v);
    const lo = (minA / t) * 100;
    const hi = 100 - (minB / t) * 100;
    if (lo >= hi) return 50;
    return Math.min(hi, Math.max(lo, v));
  }

  function set(v: number, persist = true) {
    pct = constrain(v);
    if (persist) saveSetting(`split.${storageKey}`, Math.round(pct * 10) / 10);
  }

  function pointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    document.body.style.userSelect = 'none';
    document.body.style.cursor = dir === 'h' ? 'col-resize' : 'row-resize';
  }

  function pointerMove(e: PointerEvent) {
    if (!dragging) return;
    const r = container.getBoundingClientRect();
    const v = dir === 'h' ? ((e.clientX - r.left) / r.width) * 100 : ((e.clientY - r.top) / r.height) * 100;
    set(v, false);
  }

  function pointerUp() {
    if (!dragging) return;
    dragging = false;
    document.body.style.userSelect = '';
    document.body.style.cursor = '';
    set(pct);
  }

  function keydown(e: KeyboardEvent) {
    const back = dir === 'h' ? 'ArrowLeft' : 'ArrowUp';
    const fwd = dir === 'h' ? 'ArrowRight' : 'ArrowDown';
    const step = e.shiftKey ? 8 : 2;
    if (e.key === back) set(pct - step);
    else if (e.key === fwd) set(pct + step);
    else if (e.key === 'Home') set(0);
    else if (e.key === 'End') set(100);
    else if (e.key === 'Enter') set(initial);
    else return;
    e.preventDefault();
  }

  onMount(() => {
    // Re-apply the minimums when the window (or a parent split) changes size.
    const ro = new ResizeObserver(() => {
      const c = constrain(pct);
      if (Math.abs(c - pct) > 0.01) pct = c;
    });
    ro.observe(container);
    return () => {
      ro.disconnect();
      document.body.style.userSelect = '';
      document.body.style.cursor = '';
    };
  });
</script>

<div class="split {dir}" class:dragging bind:this={container}>
  <div class="pane a" class:hidden={hide === 'a'} class:fill={hide === 'b'} style={hide ? '' : `flex-basis: ${pct}%`}>
    <slot name="a" />
  </div>
  {#if !hide}
  <!-- svelte-ignore a11y-no-noninteractive-tabindex a11y-no-noninteractive-element-interactions -->
  <div
    class="handle"
    role="separator"
    tabindex="0"
    aria-label={label}
    aria-orientation={dir === 'h' ? 'vertical' : 'horizontal'}
    aria-valuenow={Math.round(pct)}
    aria-valuemin={0}
    aria-valuemax={100}
    title="Drag to resize · double-click to reset"
    on:pointerdown={pointerDown}
    on:pointermove={pointerMove}
    on:pointerup={pointerUp}
    on:pointercancel={pointerUp}
    on:dblclick={() => set(initial)}
    on:keydown={keydown}
  >
    <span class="grip"></span>
  </div>
  {/if}
  <div class="pane b" class:hidden={hide === 'b'}>
    <slot name="b" />
  </div>
</div>

<style>
  .split {
    display: flex;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
  }
  .split.v {
    flex-direction: column;
  }
  .pane {
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  .pane.a {
    flex: 0 0 auto;
  }
  .pane.b {
    flex: 1 1 0;
  }
  .pane.a.fill {
    flex: 1 1 0;
  }
  /* Hidden, not unmounted: the editor, tutor history and runner keep their state. */
  .pane.hidden {
    display: none;
  }
  /* While dragging, stop the editor and text from swallowing pointer events. */
  .dragging .pane {
    pointer-events: none;
  }
  .handle {
    flex: none;
    position: relative;
    display: grid;
    place-items: center;
    touch-action: none;
    z-index: 2;
  }
  .h > .handle {
    width: 9px;
    cursor: col-resize;
  }
  .v > .handle {
    height: 9px;
    cursor: row-resize;
  }
  .grip {
    border-radius: 3px;
    background: var(--border-strong);
    opacity: 0;
    transition:
      opacity 0.15s var(--ease),
      background 0.15s var(--ease);
  }
  .h > .handle .grip {
    width: 3px;
    height: 36px;
  }
  .v > .handle .grip {
    width: 36px;
    height: 3px;
  }
  .handle:hover .grip,
  .handle:focus-visible .grip {
    opacity: 1;
  }
  .dragging > .handle .grip {
    opacity: 1;
    background: var(--accent);
  }
  .handle:focus-visible {
    outline-offset: -2px;
  }
</style>
