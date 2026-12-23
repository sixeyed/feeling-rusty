<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { api } from '../lib/api';
  import { toastError } from '../lib/stores';
  import { formatDuration, shortStageLabel } from '../lib/format';
  import type { CheckItem, CheckResult, CheckItemStatus, Stage, TestResult } from '../lib/types';
  import Icon from './Icon.svelte';

  export let id: string;
  /** Latest check, possibly `running` with no stages. */
  export let check: CheckResult | null;
  export let stages: Stage[];
  export let cargoAvailable = true;
  export let tutorAvailable = true;
  export let tutorBusy = false;

  const dispatch = createEventDispatcher<{ explain: { attachment: string; label: string } }>();

  const MAX_ATTACHMENT = 20000;

  // Keep the last finished result on screen (dimmed) while a new run is in flight.
  let shown: CheckResult | null = null;
  $: if (check && check.status !== 'running') shown = check;
  $: if (check === null) shown = null;
  $: running = check?.status === 'running';

  let requesting = false;
  // A click on Run shows the spinner straight away, before the `check` event arrives.
  $: if (running) requesting = false;

  async function run() {
    if (requesting || running) return;
    requesting = true;
    try {
      await api.check(id);
      setTimeout(() => (requesting = false), 4000); // safety net if no event follows
    } catch (e) {
      requesting = false;
      toastError(e, 'Couldn’t start the check');
    }
  }

  // Expansion state survives re-runs: keyed by stage/item/test, with an
  // explicit choice winning over the default.
  let toggled: Record<string, boolean> = {};

  function firstFailureKey(result: CheckResult | null): string | null {
    if (!result) return null;
    for (const s of result.stages)
      for (const [i, item] of s.items.entries())
        for (const tst of item.tests) if (tst.status === 'failed') return testKey(s.stage, i, tst.name);
    return null;
  }
  $: autoOpen = firstFailureKey(shown);

  const testKey = (stage: string, item: number, name: string) => `t/${stage}/${item}/${name}`;
  const rawKey = (stage: string, item: number) => `r/${stage}/${item}`;

  function isOpen(key: string, fallback: boolean, _t: Record<string, boolean>): boolean {
    return key in _t ? _t[key] : fallback;
  }
  function toggle(key: string, fallback: boolean) {
    toggled = { ...toggled, [key]: !isOpen(key, fallback, toggled) };
  }

  /** Raw output is open by default when it is the only thing explaining a failure. */
  function rawDefault(item: CheckItem): boolean {
    if (item.status === 'build-error' || item.status === 'skipped') return true;
    return item.status === 'failed' && !item.tests.some((x) => x.status === 'failed');
  }

  function stageTitle(stageId: string): string {
    const i = stages.findIndex((s) => s.id === stageId);
    if (i === -1) return stageId;
    return shortStageLabel(stageId, i);
  }
  function stageSubtitle(stageId: string): string {
    return stages.find((s) => s.id === stageId)?.title ?? '';
  }

  function counts(item: CheckItem): string {
    if (item.tests.length === 0) return '';
    const passed = item.tests.filter((x) => x.status === 'passed').length;
    return `${passed}/${item.tests.length}`;
  }

  function clip(text: string): string {
    if (text.length <= MAX_ATTACHMENT) return text;
    return text.slice(0, MAX_ATTACHMENT) + '\n… (output truncated)';
  }

  function explainTest(item: CheckItem, tst: TestResult) {
    const body = tst.output && tst.output.trim() ? tst.output : item.output;
    dispatch('explain', { attachment: clip(`test ${tst.name} failed\n\n${body}`), label: tst.name });
  }
  function explainItem(item: CheckItem) {
    dispatch('explain', { attachment: clip(item.output), label: item.title });
  }

  function lineClass(line: string): string {
    if (/^\s*error(\[|:|\s|$)/.test(line)) return 'l-error';
    if (/^\s*warning(\[|:|\s|$)/.test(line)) return 'l-warning';
    if (/^\s*(note|help)(:|\s)/.test(line) || /^\s*= (note|help):/.test(line)) return 'l-note';
    if (/^\s*(-->|:::)\s/.test(line)) return 'l-loc';
    return '';
  }
  const lines = (text: string) => text.replace(/\n$/, '').split('\n');

  const STATUS_TEXT: Record<CheckItemStatus, string> = { passed: 'Passed', failed: 'Failed', 'build-error': 'Build error', skipped: 'Skipped' };
  const badgeClass = (status: CheckItemStatus) => (status === 'passed' ? 'ok' : status === 'skipped' ? 'warn' : 'err');
  const explainTitle = (available: boolean, busy: boolean) =>
    !available ? 'The tutor is unavailable' : busy ? 'The tutor is replying…' : 'Ask the tutor to explain this';
</script>

<section class="panel runner" aria-label="Runner">
  <header class="panel-head">
    <span class="panel-title"><Icon name="play" size={13} /> Runner</span>
    <span class="overall" aria-live="polite">
      {#if running || requesting}
        <span class="badge accent"><span class="spinner"></span> Running checks…</span>
      {:else if shown}
        <span class="badge {shown.status === 'passed' ? 'ok' : 'err'}">
          <Icon name={shown.status === 'passed' ? 'check' : 'x'} size={12} stroke={2.6} />
          {shown.status === 'passed' ? 'All checks passed' : shown.status === 'build-error' ? 'Build error' : 'Checks failed'}
        </span>
        {#if shown.duration_ms !== null}<span class="dur">{formatDuration(shown.duration_ms)}</span>{/if}
      {:else}
        <span class="dur">No run yet</span>
      {/if}
    </span>
    <span class="panel-spacer"></span>
    <button class="btn small" on:click={run} disabled={running || requesting || !cargoAvailable} title={cargoAvailable ? 'Run all checks now' : 'Cargo is not available'}>
      <Icon name="play" size={11} /> Run
    </button>
  </header>

  <div class="panel-body" class:stale={running || requesting}>
    {#if !cargoAvailable}
      <div class="notice"><Icon name="alert" size={14} /> Cargo wasn’t found, so checks can’t run. Install Rust and restart <span class="mono">rusty</span>.</div>
    {/if}
    {#if !shown}
      <div class="center-state">
        {#if running || requesting}
          <span class="spinner"></span><span>Compiling and running the tests…</span>
        {:else}
          <span>Save a file or press <strong>Run</strong> to check your work.</span>
        {/if}
      </div>
    {:else if shown.stages.length === 0}
      <div class="center-state"><span>This challenge has no automated checks.</span></div>
    {:else}
      {#each shown.stages as s (s.stage)}
        <div class="stage">
          <div class="stage-head">
            <span class="st-icon {s.status}"><Icon name={s.status === 'passed' ? 'check' : 'x'} size={12} stroke={2.8} /></span>
            <span class="stage-name">{stageTitle(s.stage)}</span>
            <span class="stage-sub">{stageSubtitle(s.stage)}</span>
            <span class="stage-status {s.status}">{STATUS_TEXT[s.status]}</span>
          </div>

          {#each s.items as item, i}
            {@const rk = rawKey(s.stage, i)}
            {@const rawOpen = isOpen(rk, rawDefault(item), toggled)}
            {@const hasOutput = item.output.trim().length > 0}
            <div class="item" class:output-first={item.status === 'build-error'}>
              <div class="item-head">
                <span class="item-title">{item.title}</span>
                {#if item.kind !== 'test'}<span class="badge kind">{item.kind}</span>{/if}
                {#if counts(item)}<span class="count mono" class:all={item.status === 'passed'}>{counts(item)}</span>{/if}
                {#if item.status === 'build-error'}
                  <span class="badge err">build error</span>
                {:else if item.tests.length === 0}
                  <span class="badge {badgeClass(item.status)}">{STATUS_TEXT[item.status].toLowerCase()}</span>
                {/if}
                <span class="panel-spacer"></span>
                {#if item.status !== 'passed' && item.status !== 'skipped' && rawDefault(item) && hasOutput}
                  <button class="btn small explain" disabled={!tutorAvailable || tutorBusy} title={explainTitle(tutorAvailable, tutorBusy)} on:click={() => explainItem(item)}>
                    <Icon name="spark" size={12} /> Explain
                  </button>
                {/if}
              </div>

              {#if item.tests.length > 0}
                <ul class="tests">
                  {#each item.tests as tst (tst.name)}
                    {@const tk = testKey(s.stage, i, tst.name)}
                    {@const failed = tst.status === 'failed'}
                    {@const open = failed && isOpen(tk, tk === autoOpen, toggled)}
                    <li class="test {tst.status}">
                      <div class="test-row">
                        {#if failed}
                          <button class="test-main" on:click={() => toggle(tk, tk === autoOpen)} aria-expanded={open}>
                            <span class="t-icon"><Icon name="x" size={12} stroke={2.8} /></span>
                            <span class="t-name mono">{tst.name}</span>
                            <span class="chev" class:open><Icon name="chevron-right" size={12} /></span>
                          </button>
                          <button class="btn small explain" disabled={!tutorAvailable || tutorBusy} title={explainTitle(tutorAvailable, tutorBusy)} on:click={() => explainTest(item, tst)}>
                            <Icon name="spark" size={12} /> Explain
                          </button>
                        {:else}
                          <div class="test-main static">
                            <span class="t-icon">
                              <Icon name={tst.status === 'passed' ? 'check' : 'minus'} size={12} stroke={2.8} />
                            </span>
                            <span class="t-name mono">{tst.name}</span>
                            {#if tst.status !== 'passed'}<span class="t-note">{tst.status === 'ignored' ? 'ignored' : 'not run'}</span>{/if}
                          </div>
                        {/if}
                      </div>
                      {#if open}
                        <pre class="out test-out">{#if tst.output && tst.output.trim()}{#each lines(tst.output) as line}<span class={lineClass(line)}>{line}{'\n'}</span>{/each}{:else}<span class="l-note">No output was captured for this test. See the raw output below.</span>{/if}</pre>
                      {/if}
                    </li>
                  {/each}
                </ul>
              {/if}

              {#if hasOutput}
                <button class="raw-toggle" on:click={() => toggle(rk, rawDefault(item))} aria-expanded={rawOpen}>
                  <span class="chev" class:open={rawOpen}><Icon name="chevron-right" size={12} /></span>
                  {item.kind === 'test' ? 'Compiler and test output' : 'Output'}
                </button>
                {#if rawOpen}
                  <pre class="out">{#each lines(item.output) as line}<span class={lineClass(line)}>{line}{'\n'}</span>{/each}</pre>
                {/if}
              {/if}
            </div>
          {/each}
        </div>
      {/each}
    {/if}
  </div>
</section>

<style>
  .overall {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .dur {
    font-size: 11.5px;
    color: var(--text-3);
    white-space: nowrap;
  }
  .panel-body {
    transition: opacity 0.2s var(--ease);
  }
  .panel-body.stale > :global(.stage) {
    opacity: 0.55;
  }
  .notice {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 10px 12px 0;
    padding: 8px 10px;
    border-radius: var(--radius-s);
    background: var(--err-soft);
    font-size: 12.5px;
  }
  .notice :global(svg) {
    color: var(--err);
  }
  .stage {
    padding: 10px 12px 4px;
    transition: opacity 0.2s var(--ease);
  }
  .stage + .stage {
    border-top: 1px solid var(--border);
  }
  .stage-head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }
  .st-icon {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--err-soft);
    color: var(--err);
  }
  .st-icon.passed {
    background: var(--ok-soft);
    color: var(--ok);
  }
  .stage-name {
    font-weight: 600;
    font-size: 13px;
  }
  .stage-sub {
    flex: 1;
    min-width: 0;
    color: var(--text-3);
    font-size: 12.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .stage-status {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--err);
  }
  .stage-status.passed {
    color: var(--ok);
  }

  .item {
    margin: 0 0 8px 8px;
    padding-left: 16px;
    border-left: 1px solid var(--border);
  }
  /* A build error is the story; the tests that never ran come after it. */
  .item.output-first {
    display: flex;
    flex-direction: column;
    align-items: stretch;
  }
  .item.output-first > .item-head {
    order: 0;
  }
  .item.output-first > .raw-toggle {
    order: 1;
    align-self: flex-start;
  }
  .item.output-first > .out {
    order: 2;
  }
  .item.output-first > .tests {
    order: 3;
  }
  .item-head {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 26px;
  }
  .item-title {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-2);
  }
  .count {
    font-size: 11.5px;
    color: var(--err);
  }
  .count.all {
    color: var(--ok);
  }

  .tests {
    list-style: none;
    margin: 2px 0 4px;
    padding: 0;
  }
  .test-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .test-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 6px;
    margin-left: -6px;
    border: none;
    border-radius: var(--radius-s);
    background: none;
    text-align: left;
    color: var(--text);
  }
  button.test-main {
    cursor: pointer;
  }
  button.test-main:hover {
    background: var(--panel-2);
  }
  .t-icon {
    color: var(--text-3);
    flex: none;
  }
  .test.passed .t-icon {
    color: var(--ok);
  }
  .test.failed .t-icon {
    color: var(--err);
  }
  .t-name {
    font-size: 12.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .test.ignored .t-name,
  .test.not-run .t-name {
    color: var(--text-3);
  }
  .t-note {
    font-size: 11px;
    color: var(--text-3);
  }
  .chev {
    display: inline-grid;
    color: var(--text-3);
    transition: transform 0.15s var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .explain {
    color: var(--accent);
    border-color: var(--accent-line);
    background: var(--accent-soft);
    flex: none;
  }
  .explain:hover:not(:disabled) {
    color: var(--accent-strong);
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .raw-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 6px;
    margin-left: -6px;
    border: none;
    border-radius: var(--radius-s);
    background: none;
    font-size: 12px;
    color: var(--text-3);
    cursor: pointer;
  }
  .raw-toggle:hover {
    color: var(--text);
    background: var(--panel-2);
  }
  .out {
    margin: 4px 0 8px;
    padding: 10px 12px;
    max-height: 420px;
    overflow: auto;
    background: var(--code-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-s);
    font-size: 12px;
    line-height: 1.5;
    white-space: pre;
    tab-size: 4;
    color: var(--text-2);
    animation: fade 0.15s var(--ease);
  }
  .test-out {
    margin-left: 20px;
    border-left: 2px solid color-mix(in srgb, var(--err) 55%, transparent);
  }
  .out :global(.l-error) {
    color: var(--err);
    font-weight: 600;
  }
  .out :global(.l-warning) {
    color: var(--warn);
    font-weight: 600;
  }
  .out :global(.l-note) {
    color: var(--info);
  }
  .out :global(.l-loc) {
    color: var(--text-3);
  }
</style>
