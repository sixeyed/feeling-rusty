<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorMessage } from '../lib/api';
  import { challengeHref, loadSetting, saveSetting } from '../lib/stores';
  import { KIND_LABEL, STATUS_LABEL } from '../lib/format';
  import type { AppState, ChallengeSummary } from '../lib/types';
  import Icon from './Icon.svelte';
  import Mark from './Mark.svelte';
  import StageDots from './StageDots.svelte';
  import ThemeToggle from './ThemeToggle.svelte';

  let state: AppState | null = null;
  let error: string | null = null;
  let loading = true;

  async function load(quiet = false) {
    if (!quiet) loading = true;
    try {
      state = await api.state();
      error = null;
    } catch (e) {
      // Keep showing what we have if a background refresh fails.
      if (!state || !quiet) error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();
    const refresh = () => {
      if (document.visibilityState === 'visible') load(true);
    };
    document.addEventListener('visibilitychange', refresh);
    window.addEventListener('focus', refresh);
    return () => {
      document.removeEventListener('visibilitychange', refresh);
      window.removeEventListener('focus', refresh);
    };
  });

  // Levels the learner has folded away, remembered in this browser.
  let collapsed: number[] = loadSetting<number[]>('home.collapsed', []);

  function toggleLevel(level: number) {
    collapsed = collapsed.includes(level) ? collapsed.filter((l) => l !== level) : [...collapsed, level];
    saveSetting('home.collapsed', collapsed);
  }

  $: all = state ? state.levels.flatMap((l) => l.challenges) : [];
  $: suggested = state && state.suggested ? (all.find((c) => c.id === state?.suggested) ?? null) : null;
  $: suggestedLevel = suggested && state ? state.levels.find((l) => l.level === suggested?.level) : undefined;

  function cta(c: ChallengeSummary): string {
    return c.status === 'new' ? 'Start here' : 'Continue';
  }

  function levelDone(cs: ChallengeSummary[]): number {
    return cs.filter((c) => c.status === 'passed' || c.status === 'mastered').length;
  }

  const two = (n: number) => String(n).padStart(2, '0');
</script>

<div class="page">
  <header class="top">
    <a class="brand" href="#/" aria-label="Feeling Rusty? home">
      <Mark size={28} />
      <span class="name">Feeling Rusty?</span>
    </a>
    <div class="top-right">
      {#if state?.cargo.available && state.cargo.version}
        <span class="tool-chip mono" title="Toolchain found on your PATH">{state.cargo.version}</span>
      {/if}
      <ThemeToggle />
    </div>
  </header>

  <main>
    {#if loading && !state}
      <div class="center-state" style="min-height: 50vh"><span class="spinner"></span><span>Loading the challenges…</span></div>
    {:else if error && !state}
      <div class="center-state" style="min-height: 50vh">
        <span class="err-icon"><Icon name="alert" size={26} /></span>
        <h2>Couldn’t load the level map</h2>
        <p>{error}</p>
        <button class="btn" on:click={() => load()}><Icon name="reset" size={14} /> Try again</button>
      </div>
    {:else if state}
      {#if !state.cargo.available}
        <div class="banner err" role="alert">
          <Icon name="alert" size={18} />
          <div>
            <strong>Cargo wasn’t found on your PATH.</strong>
            Checks can’t run without the Rust toolchain. Install it from <span class="mono">rustup.rs</span>, then restart
            <span class="mono">rusty</span>.
          </div>
        </div>
      {/if}
      {#if !state.tutor.available}
        <div class="banner warn" role="status">
          <Icon name="spark" size={18} />
          <div>
            <strong>The tutor is unavailable.</strong>
            {state.tutor.reason ?? 'Claude Code was not found.'}
            Everything else works. To enable it, install Claude Code and sign in, then restart <span class="mono">rusty</span>; in the container, pass a token as
            <span class="mono">CLAUDE_CODE_OAUTH_TOKEN</span>.
          </div>
        </div>
      {/if}

      <section class="hero">
        <div class="hero-copy">
          <p class="eyebrow">Practice, one challenge at a time</p>
          <h1>From first <code>fn main</code> to fixing <em>real issues</em>.</h1>
          <p class="lede">
            Eleven levels of short, machine-checked challenges on the real toolchain. Write the code, read the compiler, ask the
            tutor when you’re stuck.
          </p>
        </div>

        {#if suggested}
          <a class="next" href={challengeHref(suggested.id)}>
            <span class="eyebrow next-eyebrow">{suggested.status === 'new' ? 'Suggested next' : 'Pick up where you left off'}</span>
            <span class="next-title">{suggested.title}</span>
            <span class="next-meta">
              Level {suggested.level}{suggestedLevel ? ` · ${suggestedLevel.title}` : ''} · about {suggested.estimate_minutes} min
            </span>
            <span class="next-summary">{suggested.summary}</span>
            <span class="next-foot">
              <span class="btn primary large">{cta(suggested)} <Icon name="arrow-right" size={16} /></span>
              <StageDots total={suggested.stages_total} done={suggested.stages_done} status={suggested.status} />
            </span>
          </a>
        {/if}
      </section>

      <div class="levels">
        {#each state.levels as level (level.level)}
          {@const done = levelDone(level.challenges)}
          {@const open = !collapsed.includes(level.level)}
          <section class="level" class:soon={!level.available} class:collapsed={!open} aria-labelledby="level-{level.level}">
            <div class="level-head">
              <span class="level-num" aria-hidden="true">{two(level.level)}</span>
              <div class="level-text">
                <h2 id="level-{level.level}">
                  <button
                    type="button"
                    class="level-toggle"
                    aria-expanded={open}
                    aria-controls="level-{level.level}-body"
                    on:click={() => toggleLevel(level.level)}
                  >
                    <span class="sr">Level {level.level}: </span>{level.title}
                    <span class="chevron" class:open><Icon name="chevron-right" size={16} /></span>
                  </button>
                </h2>
                <p>{level.description}</p>
              </div>
              {#if !level.available}
                <span class="level-count"><Icon name="lock" size={12} /> Not open yet</span>
              {:else if level.challenges.length > 0}
                <span class="level-count" class:complete={done === level.challenges.length}>
                  {done} of {level.challenges.length} passed
                </span>
              {/if}
            </div>

            <div id="level-{level.level}-body" hidden={!open}>
            {#if level.challenges.length === 0}
              <p class="empty">Challenges for this level are on the way.</p>
            {:else if !level.available}
              <div class="cards" aria-label="Challenges in progress, not open yet">
                {#each level.challenges as c (c.id)}
                  <div class="card locked" aria-disabled="true">
                    <span class="card-top">
                      <span class="badge kind" title={KIND_LABEL[c.kind]}>{c.kind}</span>
                      <span class="est"><Icon name="clock" size={12} /> {c.estimate_minutes} min</span>
                    </span>
                    <span class="card-title">{c.title}</span>
                    <span class="card-summary">{c.summary}</span>
                    <span class="card-foot"><span class="status"><Icon name="lock" size={12} /> Not open yet</span></span>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="cards">
                {#each level.challenges as c (c.id)}
                  {@const isNext = c.id === state.suggested}
                  <a class="card status-{c.status}" class:suggested={isNext} href={challengeHref(c.id)}>
                    <span class="card-top">
                      <span class="badge kind" title={KIND_LABEL[c.kind]}>{c.kind}</span>
                      <span class="est"><Icon name="clock" size={12} /> {c.estimate_minutes} min</span>
                    </span>
                    <span class="card-title">{c.title}</span>
                    <span class="card-summary">{c.summary}</span>
                    <span class="card-foot">
                      <span class="status s-{c.status}">
                        {#if c.status === 'passed' || c.status === 'mastered'}<Icon name="check" size={13} stroke={2.4} />{/if}
                        {STATUS_LABEL[c.status]}
                      </span>
                      <StageDots total={c.stages_total} done={c.stages_done} status={c.status} />
                      {#if isNext}
                        <span class="card-cta">{cta(c)} <Icon name="arrow-right" size={13} /></span>
                      {/if}
                    </span>
                  </a>
                {/each}
              </div>
            {/if}
            </div>
          </section>
        {/each}
      </div>

      <footer class="foot">
        <span>Workspaces live in <span class="mono">{state.workspace_root}</span></span>
        <span>Feeling Rusty? <span class="mono">{state.version}</span></span>
      </footer>
    {/if}
  </main>
</div>

<style>
  .page {
    min-height: 100%;
    background:
      radial-gradient(900px 420px at 85% -120px, var(--accent-soft), transparent 70%),
      var(--bg);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    max-width: 1180px;
    margin: 0 auto;
    padding: 18px 28px;
  }
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    color: var(--text);
    text-decoration: none;
  }
  .name {
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .top-right {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .tool-chip {
    font-size: 11.5px;
    color: var(--text-3);
  }

  main {
    max-width: 1180px;
    margin: 0 auto;
    padding: 8px 28px 64px;
  }

  .banner {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    padding: 12px 16px;
    margin-bottom: 12px;
    border-radius: var(--radius);
    border: 1px solid;
    font-size: 13.5px;
    color: var(--text);
  }
  .banner :global(svg) {
    margin-top: 2px;
  }
  .banner.err {
    border-color: color-mix(in srgb, var(--err) 45%, transparent);
    background: var(--err-soft);
  }
  .banner.err :global(svg) {
    color: var(--err);
  }
  .banner.warn {
    border-color: color-mix(in srgb, var(--warn) 40%, transparent);
    background: var(--warn-soft);
  }
  .banner.warn :global(svg) {
    color: var(--warn);
  }

  .hero {
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(320px, 0.85fr);
    gap: 40px;
    align-items: center;
    padding: 36px 0 52px;
  }
  .hero h1 {
    margin: 12px 0 16px;
    font-family: var(--font-display);
    font-size: clamp(34px, 4.2vw, 52px);
    font-weight: 500;
    line-height: 1.06;
    letter-spacing: -0.025em;
    font-variation-settings: 'opsz' 144;
  }
  .hero h1 code {
    font-size: 0.72em;
    padding: 0.08em 0.3em;
    border-radius: 8px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    letter-spacing: -0.02em;
  }
  .hero h1 em {
    color: var(--accent);
    font-style: italic;
  }
  .lede {
    max-width: 52ch;
    font-size: 16px;
    color: var(--text-2);
  }

  .next {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 22px 24px 20px;
    border-radius: var(--radius-l);
    border: 1px solid var(--accent-line);
    background:
      linear-gradient(160deg, var(--accent-soft), transparent 60%),
      var(--panel);
    color: var(--text);
    text-decoration: none;
    box-shadow: var(--shadow);
    transition:
      transform 0.2s var(--ease),
      border-color 0.2s var(--ease);
  }
  .next:hover {
    transform: translateY(-2px);
    border-color: var(--accent);
    color: var(--text);
  }
  .next-eyebrow {
    color: var(--accent);
  }
  .next-title {
    font-family: var(--font-display);
    font-size: 26px;
    font-weight: 550;
    line-height: 1.15;
    letter-spacing: -0.015em;
  }
  .next-meta {
    font-size: 12.5px;
    color: var(--text-3);
  }
  .next-summary {
    margin-top: 4px;
    color: var(--text-2);
  }
  .next-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 14px;
  }

  .levels {
    display: flex;
    flex-direction: column;
    gap: 44px;
  }
  .level-head {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: 18px;
    align-items: baseline;
    padding-bottom: 14px;
    margin-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }
  .level-num {
    font-family: var(--font-display);
    font-size: 40px;
    font-weight: 400;
    line-height: 1;
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.03em;
    opacity: 0.9;
  }
  .level-text h2 {
    font-family: var(--font-display);
    font-size: 22px;
    font-weight: 550;
    letter-spacing: -0.01em;
  }
  .level-toggle {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    letter-spacing: inherit;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .level-toggle:hover .chevron {
    color: var(--text);
  }
  .chevron {
    display: inline-flex;
    color: var(--text-3);
    transition: transform 0.15s ease;
  }
  .chevron.open {
    transform: rotate(90deg);
  }
  .level.collapsed .level-head {
    margin-bottom: 0;
  }
  @media (prefers-reduced-motion: reduce) {
    .chevron {
      transition: none;
    }
  }
  .level-text p {
    margin-top: 2px;
    color: var(--text-2);
    max-width: 78ch;
  }
  .level-count {
    font-size: 12px;
    color: var(--text-3);
    white-space: nowrap;
  }
  .level-count.complete {
    color: var(--ok);
  }
  .empty {
    color: var(--text-3);
    font-style: italic;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(256px, 1fr));
    gap: 12px;
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-height: 148px;
    padding: 14px 16px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel);
    color: var(--text);
    text-decoration: none;
    transition:
      border-color 0.15s var(--ease),
      transform 0.15s var(--ease),
      background 0.15s var(--ease);
  }
  .level.soon .level-head,
  .card.locked {
    opacity: 0.5;
  }
  .card.locked {
    cursor: not-allowed;
    filter: grayscale(1);
  }
  .card.locked:hover {
    transform: none;
    box-shadow: none;
    border-color: var(--border);
  }
  .level.soon .level-count {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .card:hover {
    border-color: var(--border-strong);
    background: var(--panel-2);
    transform: translateY(-1px);
    color: var(--text);
  }
  .card.suggested {
    border-color: var(--accent-line);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  .card-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .est {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
    color: var(--text-3);
  }
  .card-title {
    margin-top: 4px;
    font-size: 15.5px;
    font-weight: 600;
    line-height: 1.3;
  }
  .card-summary {
    flex: 1;
    font-size: 13px;
    color: var(--text-2);
    line-height: 1.45;
  }
  .card-foot {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 6px;
    font-size: 12px;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-weight: 600;
    color: var(--text-3);
  }
  .status.s-started {
    color: var(--accent);
  }
  .status.s-passed,
  .status.s-mastered {
    color: var(--ok);
  }
  .card-cta {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-left: auto;
    font-weight: 600;
    color: var(--accent);
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 24px;
    margin-top: 56px;
    padding-top: 16px;
    border-top: 1px solid var(--border);
    font-size: 12px;
    color: var(--text-3);
  }
  .err-icon {
    color: var(--err);
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  @media (max-width: 900px) {
    .hero {
      grid-template-columns: 1fr;
      gap: 24px;
      padding-top: 16px;
    }
  }
</style>
