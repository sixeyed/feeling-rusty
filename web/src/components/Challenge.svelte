<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { fly } from 'svelte/transition';
  import { api, errorMessage } from '../lib/api';
  import { loadSetting, saveSetting, toastError } from '../lib/stores';
  import { KIND_LABEL, STATUS_LABEL, formatElapsed, shortStageLabel } from '../lib/format';
  import type { AppState, ChallengeDetail, CheckResult } from '../lib/types';
  import EditorPanel from './EditorPanel.svelte';
  import Icon from './Icon.svelte';
  import Mark from './Mark.svelte';
  import Markdown from './Markdown.svelte';
  import ProblemPanel from './ProblemPanel.svelte';
  import RunnerPanel from './RunnerPanel.svelte';
  import SplitPane from './SplitPane.svelte';
  import ThemeToggle from './ThemeToggle.svelte';
  import TutorPanel from './TutorPanel.svelte';

  export let id: string;

  const HEARTBEAT_SECONDS = 15;

  let detail: ChallengeDetail | null = null;
  let app: AppState | null = null;
  let loading = true;
  let error: string | null = null;
  let starting = false;

  let check: CheckResult | null = null;
  let selected = 'core';
  let connected = true;
  let everConnected = false;
  let notice: { title: string; body: string } | null = null;
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  let resets = 0;
  let tutorBusy = false;
  let elapsed = 0;

  // Which panels are showing. The editor always is; hiding the rest gives it
  // the whole window, which is what you want on a small screen.
  type PanelName = 'problem' | 'runner' | 'tutor';
  const PANELS: { name: PanelName; label: string; icon: string }[] = [
    { name: 'problem', label: 'Problem', icon: 'book' },
    { name: 'runner', label: 'Runner', icon: 'play' },
    { name: 'tutor', label: 'Tutor', icon: 'spark' },
  ];
  let shown: Record<PanelName, boolean> = {
    problem: true,
    runner: true,
    tutor: true,
    ...loadSetting<Partial<Record<PanelName, boolean>>>('panels', {}),
  };
  function togglePanel(name: PanelName) {
    shown = { ...shown, [name]: !shown[name] };
    saveSetting('panels', shown);
  }

  let editor: EditorPanel | undefined;
  let tutor: TutorPanel | undefined;
  let unsubscribe: (() => void) | null = null;
  let destroyed = false;

  $: titles = app ? Object.fromEntries(app.levels.flatMap((l) => l.challenges).map((c) => [c.id, c.title])) : {};
  $: tutorAvailable = app ? app.tutor.available : true;
  $: cargoAvailable = app ? app.cargo.available : true;
  $: prerequisites = detail ? detail.prerequisites.filter((p) => p !== id) : [];

  function initialStage(d: ChallengeDetail): string {
    return (d.stages.find((s) => s.state === 'active') ?? d.stages[0])?.id ?? 'core';
  }

  function showNotice(title: string, body: string) {
    notice = { title, body };
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), 8000);
  }

  /** Take a fresh ChallengeDetail and work out what changed since the last one. */
  function applyDetail(next: ChallengeDetail) {
    const prev = detail;
    detail = next;
    elapsed = Math.max(elapsed, next.elapsed_seconds);
    if (next.check && (!check || next.check.seq >= check.seq)) {
      // Don't let a stale snapshot replace a finished result with the same run's "running".
      if (!(check && next.check.seq === check.seq && next.check.status === 'running')) check = next.check;
    }
    if (!prev || !prev.started) {
      selected = initialStage(next);
      return;
    }
    if (!next.stages.some((s) => s.id === selected)) selected = initialStage(next);

    const before = new Map(prev.stages.map((s) => [s.id, s.state]));
    const passedNow = next.stages.filter((s) => s.state === 'passed' && before.get(s.id) !== 'passed' && before.has(s.id));
    if (passedNow.length === 0) return;

    const unlocked = next.stages.find((s) => s.state === 'active' && before.get(s.id) === 'locked');
    const last = passedNow[passedNow.length - 1];
    const label = shortStageLabel(last.id, next.stages.indexOf(last));
    if (unlocked) {
      selected = unlocked.id;
      showNotice(
        `${label} passed`,
        `${shortStageLabel(unlocked.id, next.stages.indexOf(unlocked))} is unlocked. The walkthrough for ${label.toLowerCase()} is on its tab.`,
      );
    } else if (next.stages.every((s) => s.state === 'passed' || s.state === 'revealed')) {
      showNotice('Every stage done', 'Nicely worked. The walkthroughs and the reference solution are in the Problem panel.');
    } else {
      showNotice(`${label} passed`, 'The walkthrough is now on its tab.');
    }
  }

  async function refetch() {
    try {
      const next = await api.challenge(id);
      if (!destroyed) applyDetail(next);
    } catch (e) {
      if (!destroyed) toastError(e, 'Couldn’t refresh the challenge');
    }
  }

  function subscribe() {
    unsubscribe?.();
    unsubscribe = api.events(id, {
      check(result) {
        if (!check || result.seq >= check.seq) check = result;
      },
      files(paths) {
        editor?.filesChanged(paths);
      },
      progress() {
        refetch();
      },
      status(isConnected, reconnected) {
        connected = isConnected;
        if (isConnected) everConnected = true;
        if (reconnected) {
          // Events may have been missed while the stream was down.
          refetch();
          editor?.filesChanged([]);
        }
      },
    });
  }

  $: if (detail?.started && !unsubscribe && !destroyed) subscribe();

  async function load() {
    loading = true;
    error = null;
    try {
      const [d, s] = await Promise.all([api.challenge(id), api.state().catch(() => null)]);
      if (destroyed) return;
      app = s;
      applyDetail(d);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  async function start() {
    if (starting) return;
    starting = true;
    try {
      applyDetail(await api.start(id));
    } catch (e) {
      toastError(e, 'Couldn’t start the challenge');
    } finally {
      starting = false;
    }
  }

  function onReset(e: CustomEvent<ChallengeDetail>) {
    detail = null; // treat as a fresh load: no "stage passed" comparisons across a reset
    check = e.detail.check;
    applyDetail(e.detail);
    resets += 1; // remount editor and tutor against the new workspace
  }

  async function explain(e: CustomEvent<{ attachment: string; label: string }>) {
    if (!tutor) return;
    tutor.attention();
    await tutor.send('explain', 'Explain this failure', e.detail.attachment);
  }

  onMount(() => {
    load();
    const clock = setInterval(() => {
      if (detail?.started && document.visibilityState === 'visible') elapsed += 1;
    }, 1000);
    const beat = setInterval(() => {
      if (detail?.started && document.visibilityState === 'visible') {
        api.heartbeat(id, HEARTBEAT_SECONDS).catch(() => {});
      }
    }, HEARTBEAT_SECONDS * 1000);
    return () => {
      clearInterval(clock);
      clearInterval(beat);
    };
  });

  onDestroy(() => {
    destroyed = true;
    unsubscribe?.();
    clearTimeout(noticeTimer);
  });
</script>

<svelte:head>
  <title>{detail ? `${detail.title} · Feeling Rusty?` : 'Feeling Rusty?'}</title>
</svelte:head>

<div class="shell">
  <header class="bar">
    <a class="btn ghost icon" href="#/" title="Back to the level map" aria-label="Back to the level map"><Icon name="arrow-left" /></a>
    <a class="brand" href="#/" aria-label="Feeling Rusty? home"><Mark size={24} /></a>
    {#if detail}
      <span class="crumb">Level {detail.level}</span>
      <span class="sep" aria-hidden="true">/</span>
      <h1>{detail.title}</h1>
      <span class="badge {detail.status === 'passed' || detail.status === 'mastered' ? 'ok' : detail.status === 'started' ? 'accent' : ''}">
        {STATUS_LABEL[detail.status]}
      </span>
    {/if}
    <span class="grow"></span>
    {#if detail?.started}
      {#if everConnected && !connected}
        <span class="conn" role="status"><span class="spinner"></span> Reconnecting to the engine…</span>
      {/if}
      <span class="clock mono" title="Time spent with this challenge open (informational)">
        <Icon name="clock" size={13} />
        {formatElapsed(elapsed)}
      </span>
      <div class="panel-toggles" role="group" aria-label="Show or hide panels">
        {#each PANELS as p (p.name)}
          <button
            class="btn ghost small toggle"
            class:on={shown[p.name]}
            aria-pressed={shown[p.name]}
            title="{shown[p.name] ? 'Hide' : 'Show'} the {p.label.toLowerCase()} panel"
            on:click={() => togglePanel(p.name)}
          >
            <Icon name={p.icon} size={13} /><span class="toggle-label">{p.label}</span>
          </button>
        {/each}
      </div>
    {/if}
    <ThemeToggle />
  </header>

  {#if loading && !detail}
    <div class="center-state"><span class="spinner"></span><span>Loading challenge…</span></div>
  {:else if error && !detail}
    <div class="center-state">
      <span class="err-icon"><Icon name="alert" size={26} /></span>
      <h2>Couldn’t load this challenge</h2>
      <p>{error}</p>
      <div class="row">
        <button class="btn" on:click={load}><Icon name="reset" size={14} /> Try again</button>
        <a class="btn ghost" href="#/">Back to the level map</a>
      </div>
    </div>
  {:else if detail && !detail.started}
    <div class="prestart">
      <article class="start-card">
        <p class="eyebrow">Level {detail.level} · {KIND_LABEL[detail.kind]}</p>
        <h2>{detail.title}</h2>
        <p class="summary">{detail.summary}</p>
        <div class="facts">
          <span><Icon name="clock" size={14} /> about {detail.estimate_minutes} min</span>
          {#if detail.stages_total > 0}
            <span><Icon name="flag" size={14} /> {detail.stages_total} {detail.stages_total === 1 ? 'stage' : 'stages'}</span>
          {/if}
          {#each detail.topics as topic}<span class="topic mono">{topic}</span>{/each}
        </div>
        {#if prerequisites.length}
          <p class="prereq">
            You may want to do
            {#each prerequisites as p, i}{#if i > 0}{i === prerequisites.length - 1 ? ' and ' : ', '}{/if}<a href="#/c/{encodeURIComponent(p)}">{titles[p] ?? p}</a>{/each}
            first. It’s only a suggestion.
          </p>
        {/if}
        {#if detail.intro.trim()}
          <div class="intro"><Markdown source={detail.intro} /></div>
        {/if}
        {#if !cargoAvailable}
          <p class="warn"><Icon name="alert" size={14} /> Cargo wasn’t found, so checks won’t run until Rust is installed.</p>
        {/if}
        <div class="start-row">
          <button class="btn primary large" on:click={start} disabled={starting}>
            {#if starting}<span class="spinner"></span> Setting up your workspace…{:else}Start challenge <Icon name="arrow-right" size={16} />{/if}
          </button>
          <span class="start-note">Copies the starter project into your workspace folder.</span>
        </div>
      </article>
    </div>
  {:else if detail}
    <div class="work">
      <SplitPane storageKey="main" initial={27} minA={270} minB={620} label="Resize problem panel" hide={shown.problem ? null : 'a'}>
        <svelte:fragment slot="a">
          <ProblemPanel {detail} {titles} bind:selected on:detail={(e) => applyDetail(e.detail)} on:reset={onReset} />
        </svelte:fragment>
        <svelte:fragment slot="b">
          <SplitPane storageKey="right" initial={63} minA={340} minB={260} label="Resize tutor panel" hide={shown.tutor ? null : 'b'}>
            <svelte:fragment slot="a">
              <SplitPane dir="v" storageKey="centre" initial={58} minA={140} minB={110} label="Resize editor and runner" hide={shown.runner ? null : 'b'}>
                <svelte:fragment slot="a">
                  {#key resets}
                    <EditorPanel {id} bind:this={editor} />
                  {/key}
                </svelte:fragment>
                <svelte:fragment slot="b">
                  <RunnerPanel {id} {check} stages={detail.stages} {cargoAvailable} {tutorAvailable} {tutorBusy} on:explain={explain} />
                </svelte:fragment>
              </SplitPane>
            </svelte:fragment>
            <svelte:fragment slot="b">
              {#key resets}
                <TutorPanel
                  {id}
                  bind:this={tutor}
                  bind:busy={tutorBusy}
                  available={tutorAvailable}
                  reason={app?.tutor.reason ?? null}
                  canReview={detail.status === 'passed' || detail.status === 'mastered'}
                />
              {/key}
            </svelte:fragment>
          </SplitPane>
        </svelte:fragment>
      </SplitPane>
    </div>
  {/if}

  {#if notice}
    <div class="notice" role="status" transition:fly={{ y: -10, duration: 220 }}>
      <span class="notice-icon"><Icon name="check" size={15} stroke={2.6} /></span>
      <div>
        <strong>{notice.title}</strong>
        <span>{notice.body}</span>
      </div>
      <button class="btn ghost icon small" on:click={() => (notice = null)} aria-label="Dismiss"><Icon name="x" size={13} /></button>
    </div>
  {/if}
</div>

<style>
  .shell {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--bg);
  }
  .panel-toggles {
    display: flex;
    gap: 2px;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .toggle {
    gap: 5px;
    color: var(--text-3);
  }
  .toggle.on {
    color: var(--text);
    background: var(--panel-3);
  }
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 46px;
    padding: 0 10px;
    border-bottom: 1px solid var(--border);
    background: var(--panel);
    min-width: 0;
  }
  .brand {
    text-decoration: none;
  }
  .crumb {
    font-size: 12.5px;
    color: var(--text-3);
    white-space: nowrap;
    margin-left: 4px;
  }
  .sep {
    color: var(--border-strong);
  }
  .bar h1 {
    font-size: 14.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }
  .grow {
    flex: 1;
  }
  .clock {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    padding: 0 6px;
  }
  .conn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    color: var(--warn);
    white-space: nowrap;
  }
  .work {
    flex: 1;
    min-height: 0;
    padding: 8px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .err-icon {
    color: var(--err);
  }

  .prestart {
    flex: 1;
    overflow: auto;
    padding: 48px 24px 64px;
    background: radial-gradient(800px 380px at 50% -140px, var(--accent-soft), transparent 70%);
  }
  .start-card {
    max-width: 720px;
    margin: 0 auto;
    padding: 32px 36px 30px;
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--panel);
    box-shadow: var(--shadow);
    animation: rise 0.25s var(--ease);
  }
  .start-card h2 {
    margin: 8px 0 8px;
    font-family: var(--font-display);
    font-size: 36px;
    font-weight: 500;
    letter-spacing: -0.02em;
    line-height: 1.1;
  }
  .summary {
    font-size: 16px;
    color: var(--text-2);
  }
  .facts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    margin: 16px 0 4px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .facts span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .topic {
    padding: 1px 7px;
    border-radius: 4px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    font-size: 11px;
  }
  .prereq {
    margin-top: 14px;
    padding: 8px 12px;
    border-left: 2px solid var(--info);
    background: var(--info-soft);
    border-radius: 0 var(--radius-s) var(--radius-s) 0;
    font-size: 13px;
    color: var(--text-2);
  }
  .intro {
    margin-top: 20px;
    padding-top: 20px;
    border-top: 1px solid var(--border);
  }
  .warn {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 16px;
    color: var(--warn);
    font-size: 13px;
  }
  .start-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
    margin-top: 26px;
  }
  .start-note {
    font-size: 12.5px;
    color: var(--text-3);
  }

  .notice {
    position: absolute;
    top: 56px;
    left: 50%;
    translate: -50% 0;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: min(560px, calc(100% - 32px));
    padding: 10px 10px 10px 14px;
    border: 1px solid color-mix(in srgb, var(--ok) 50%, transparent);
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--ok) 9%, var(--panel-2));
    box-shadow: var(--shadow);
    font-size: 13px;
  }
  .notice strong {
    display: block;
    font-size: 14px;
  }
  .notice span {
    color: var(--text-2);
  }
  .notice-icon {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--ok);
    color: var(--panel);
    flex: none;
  }
  /* Scoped under .bar so it beats the display these set above - the CSS
     bundler hoists media queries, so source order can't be relied on. */
  @media (max-width: 820px) {
    .bar .toggle-label,
    .bar .crumb,
    .bar .sep,
    .bar .clock {
      display: none;
    }
  }
</style>
