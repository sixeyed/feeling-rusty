<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { api, ApiError } from '../lib/api';
  import { challengeHref, toast, toastError } from '../lib/stores';
  import { KIND_LABEL, STAGE_STATE_LABEL, copyText, shortStageLabel } from '../lib/format';
  import { languageForPath } from '../lib/markdown';
  import type { ChallengeDetail, Stage } from '../lib/types';
  import CodeBlock from './CodeBlock.svelte';
  import Icon from './Icon.svelte';
  import Markdown from './Markdown.svelte';

  export let detail: ChallengeDetail;
  /** Stage id currently shown. */
  export let selected: string;
  /** id -> title for prerequisite links. */
  export let titles: Record<string, string> = {};

  const dispatch = createEventDispatcher<{ detail: ChallengeDetail; reset: ChallengeDetail }>();

  const HINT_NAMES = ['Nudge', 'Concept', 'Pointer'];

  let busy: 'hint' | 'give-up' | 'reset' | 'open' | null = null;
  let confirmGiveUp = false;
  let confirmReset = false;
  let showIntro = true;
  // Hints and further reading stay out of the way until asked for.
  let showHints = false;
  let showLibrary = false;
  let copied = false;
  let solutionFile = 0;
  let body: HTMLDivElement;

  $: stage = detail.stages.find((s) => s.id === selected) ?? detail.stages[0] ?? null;
  $: stageIndex = stage ? detail.stages.indexOf(stage) : -1;
  // Leaving a stage cancels any half-made decision on it.
  $: selected, (confirmGiveUp = false);
  $: if (detail.solution && solutionFile >= detail.solution.length) solutionFile = 0;
  $: prerequisites = detail.prerequisites.filter((p) => p !== detail.id);

  function hintName(stg: Stage, i: number): string {
    return stg.hints_total === 3 ? HINT_NAMES[i] : `Hint ${i + 1}`;
  }

  function select(s: Stage) {
    if (s.state === 'locked') return;
    selected = s.id;
    body?.scrollTo({ top: 0 });
  }

  async function showHint() {
    if (!stage || busy) return;
    busy = 'hint';
    try {
      dispatch('detail', await api.hint(detail.id, stage.id));
    } catch (e) {
      toastError(e, 'Couldn’t reveal the hint');
    } finally {
      busy = null;
    }
  }

  async function giveUp() {
    if (!stage || busy) return;
    busy = 'give-up';
    try {
      dispatch('detail', await api.giveUp(detail.id, stage.id));
      confirmGiveUp = false;
    } catch (e) {
      toastError(e, 'Couldn’t give up on this stage');
    } finally {
      busy = null;
    }
  }

  async function reset() {
    if (busy) return;
    busy = 'reset';
    try {
      dispatch('reset', await api.reset(detail.id));
      confirmReset = false;
      toast('Challenge reset to the starter code.', 'info');
    } catch (e) {
      toastError(e, 'Couldn’t reset the challenge');
    } finally {
      busy = null;
    }
  }

  async function openInEditor() {
    if (busy) return;
    busy = 'open';
    try {
      await api.open(detail.id);
      toast('Opening the workspace in VS Code…', 'success');
    } catch (e) {
      if (e instanceof ApiError && e.status === 409) {
        toast('VS Code’s `code` command isn’t on your PATH. In VS Code run “Shell Command: Install ‘code’ command in PATH”, or open the folder yourself.', 'error', 9000);
      } else {
        toastError(e, 'Couldn’t open VS Code');
      }
    } finally {
      busy = null;
    }
  }

  async function copyPath() {
    if (!detail.workspace) return;
    if (await copyText(detail.workspace)) {
      copied = true;
      setTimeout(() => (copied = false), 1600);
    } else {
      toast('Couldn’t copy to the clipboard.', 'error');
    }
  }

  function stageKey(e: KeyboardEvent, i: number) {
    const dir = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!dir) return;
    for (let j = i + dir; j >= 0 && j < detail.stages.length; j += dir) {
      if (detail.stages[j].state !== 'locked') {
        e.preventDefault();
        select(detail.stages[j]);
        (document.getElementById(`stage-tab-${detail.stages[j].id}`) as HTMLElement | null)?.focus();
        return;
      }
    }
  }
</script>

<section class="panel problem" aria-label="Problem">
  <header class="panel-head">
    <span class="panel-title"><Icon name="book" size={14} /> Problem</span>
    <span class="panel-spacer"></span>
    <span class="badge kind" title={KIND_LABEL[detail.kind]}>{detail.kind}</span>
  </header>

  <div class="panel-body" bind:this={body}>
    <div class="intro-block">
      <h1>{detail.title}</h1>
      <p class="meta">
        Level {detail.level} · {KIND_LABEL[detail.kind]} · about {detail.estimate_minutes} min
      </p>
      {#if detail.topics.length}
        <p class="topics">
          {#each detail.topics as topic}<span class="topic mono">{topic}</span>{/each}
        </p>
      {/if}
      {#if prerequisites.length}
        <p class="prereq">
          You may want to do
          {#each prerequisites as p, i}{#if i > 0}{i === prerequisites.length - 1 ? ' and ' : ', '}{/if}<a href={challengeHref(p)}>{titles[p] ?? p}</a>{/each}
          first.
        </p>
      {/if}

      {#if detail.intro.trim()}
        <button class="fold" on:click={() => (showIntro = !showIntro)} aria-expanded={showIntro}>
          <span class="chev" class:open={showIntro}><Icon name="chevron-right" size={12} /></span> Introduction
        </button>
        {#if showIntro}
          <div class="intro"><Markdown source={detail.intro} /></div>
        {/if}
      {/if}
    </div>

    {#if detail.stages.length > 0 && stage}
      <div class="stepper" role="tablist" aria-label="Stages">
        {#each detail.stages as s, i (s.id)}
          <button
            id="stage-tab-{s.id}"
            class="step {s.state}"
            class:selected={s.id === stage.id}
            role="tab"
            aria-selected={s.id === stage.id}
            aria-controls="stage-panel"
            tabindex={s.id === stage.id ? 0 : -1}
            disabled={s.state === 'locked'}
            title="{s.title} — {STAGE_STATE_LABEL[s.state]}{s.state === 'locked' ? ' (finish the previous stage to unlock)' : ''}"
            on:click={() => select(s)}
            on:keydown={(e) => stageKey(e, i)}
          >
            <span class="step-icon">
              {#if s.state === 'passed'}<Icon name="check" size={11} stroke={3} />
              {:else if s.state === 'revealed'}<Icon name="flag" size={11} stroke={2.2} />
              {:else if s.state === 'locked'}<Icon name="lock" size={11} stroke={2} />
              {:else}<span class="pulse"></span>{/if}
            </span>
            {#if /^stretch\d+$/.test(s.id)}
              <span class="step-label"><span class="long">Stretch </span><span class="short">S</span>{s.id.slice(7)}</span>
            {:else}
              <span class="step-label">{shortStageLabel(s.id, i)}</span>
            {/if}
          </button>
        {/each}
      </div>

      <div class="stage" id="stage-panel" role="tabpanel" aria-labelledby="stage-tab-{stage.id}">
        <div class="stage-title">
          <h2>{stage.title}</h2>
          <span class="badge {stage.state === 'passed' ? 'ok' : stage.state === 'revealed' ? 'warn' : stage.state === 'active' ? 'accent' : ''}">
            {STAGE_STATE_LABEL[stage.state]}
          </span>
        </div>

        {#if stage.brief !== null && stage.brief.trim()}
          <Markdown source={stage.brief} />
        {:else if stage.brief !== null}
          <p class="locked-note">No brief has been written for this stage yet. The tests in the workspace are the spec.</p>
        {:else}
          <p class="locked-note"><Icon name="lock" size={14} /> Finish the previous stage to unlock this one.</p>
        {/if}

        {#if stage.state !== 'locked' && stage.hints_total > 0}
          <div class="hints">
            <button class="fold section-fold" on:click={() => (showHints = !showHints)} aria-expanded={showHints}>
              <span class="chev" class:open={showHints}><Icon name="chevron-right" size={12} /></span> Hints
              <span class="fold-count">{stage.hints.length} of {stage.hints_total} shown</span>
            </button>
            {#if showHints}
            {#each stage.hints as hint, i}
              <div class="hint">
                <span class="hint-tag"><Icon name="bulb" size={12} /> {hintName(stage, i)}</span>
                <Markdown source={hint} />
              </div>
            {/each}
            {#if stage.hints.length < stage.hints_total}
              <button class="btn small" on:click={showHint} disabled={busy !== null}>
                {#if busy === 'hint'}<span class="spinner"></span>{:else}<Icon name="bulb" size={13} />{/if}
                Show hint {stage.hints.length + 1} of {stage.hints_total}
              </button>
            {:else}
              <p class="hint-end">That’s every hint for this stage. The tutor can take it from here.</p>
            {/if}
            {/if}
          </div>
        {/if}

        {#if stage.state !== 'locked' && detail.library.length > 0}
          <div class="library">
            <button class="fold section-fold" on:click={() => (showLibrary = !showLibrary)} aria-expanded={showLibrary}>
              <span class="chev" class:open={showLibrary}><Icon name="chevron-right" size={12} /></span> Library
              <span class="fold-count">{detail.library.length} {detail.library.length === 1 ? 'topic' : 'topics'}</span>
            </button>
            {#if showLibrary}
              <p class="library-note">Reading for the topics in this challenge. Links open in a new tab.</p>
              <dl class="library-list">
                {#each detail.library as topic (topic.id)}
                  <dt>{topic.title}</dt>
                  <dd>
                    {#each topic.links as link}
                      <a href={link.url} target="_blank" rel="noopener noreferrer">{link.title}<Icon name="external" size={11} /></a>
                    {/each}
                  </dd>
                {/each}
              </dl>
            {/if}
          </div>
        {/if}

        {#if stage.state === 'active'}
          <div class="giveup">
            {#if confirmGiveUp}
              <div class="inline-confirm" role="alertdialog" aria-label="Give up on this stage">
                <p>
                  Give up on <strong>{stage.title}</strong>? You’ll see the walkthrough, and
                  {stageIndex < detail.stages.length - 1 ? 'the next stage unlocks' : 'the full solution is shown'}. This can’t be undone without resetting.
                </p>
                <button class="btn small danger" on:click={giveUp} disabled={busy !== null}>
                  {#if busy === 'give-up'}<span class="spinner"></span>{/if} Show me the answer
                </button>
                <button class="btn small" on:click={() => (confirmGiveUp = false)} disabled={busy === 'give-up'}>Keep trying</button>
              </div>
            {:else}
              <button class="link-btn" on:click={() => (confirmGiveUp = true)}>Give up on this stage</button>
            {/if}
          </div>
        {/if}

        {#if stage.walkthrough}
          <div class="walk">
            <h3 class="eyebrow"><Icon name="spark" size={12} /> Working it out</h3>
            <Markdown source={stage.walkthrough} />
          </div>
        {/if}
      </div>
    {/if}

    {#if detail.solution && detail.solution.length > 0}
      {@const file = detail.solution[solutionFile] ?? detail.solution[0]}
      <div class="solution">
        <h3 class="eyebrow">Reference solution</h3>
        <div class="sol-tabs" role="tablist" aria-label="Solution files">
          {#each detail.solution as f, i (f.path)}
            <button class="sol-tab mono" class:selected={i === solutionFile} role="tab" aria-selected={i === solutionFile} on:click={() => (solutionFile = i)}>
              {f.path}
            </button>
          {/each}
        </div>
        <CodeBlock code={file.content} lang={languageForPath(file.path)} />
      </div>
    {/if}
  </div>

  <footer class="ws">
    {#if detail.workspace}
      <div class="ws-row">
        <span class="ws-path mono" title={detail.workspace}><bdi>{detail.workspace}</bdi></span>
        <button class="btn ghost icon small" on:click={copyPath} title="Copy workspace path" aria-label="Copy workspace path">
          <Icon name={copied ? 'check' : 'copy'} size={13} />
        </button>
      </div>
    {/if}
    {#if confirmReset}
      <div class="inline-confirm" role="alertdialog" aria-label="Reset challenge">
        <p>Reset this challenge? Your code in the workspace and all progress on it are deleted.</p>
        <button class="btn small danger" on:click={reset} disabled={busy !== null}>
          {#if busy === 'reset'}<span class="spinner"></span>{/if} Delete and reset
        </button>
        <button class="btn small" on:click={() => (confirmReset = false)} disabled={busy === 'reset'}>Cancel</button>
      </div>
    {:else}
      <div class="ws-row">
        {#if detail.can_open_editor}
          <button class="btn small" on:click={openInEditor} disabled={busy !== null || !detail.workspace}>
            {#if busy === 'open'}<span class="spinner"></span>{:else}<Icon name="external" size={13} />{/if} Open in VS Code
          </button>
        {/if}
        <span class="panel-spacer"></span>
        <button class="btn ghost small" on:click={() => (confirmReset = true)}><Icon name="reset" size={12} /> Reset challenge</button>
      </div>
    {/if}
  </footer>
</section>

<style>
  .panel-body {
    padding: 16px 16px 24px;
  }
  h1 {
    font-family: var(--font-display);
    font-size: 23px;
    font-weight: 550;
    letter-spacing: -0.015em;
    line-height: 1.15;
  }
  .meta {
    margin-top: 5px;
    font-size: 12.5px;
    color: var(--text-3);
  }
  .topics {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 10px;
  }
  .topic {
    padding: 1px 7px;
    border-radius: 4px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    font-size: 10.5px;
    color: var(--text-2);
  }
  .prereq {
    margin-top: 10px;
    padding: 7px 10px;
    border-left: 2px solid var(--info);
    background: var(--info-soft);
    border-radius: 0 var(--radius-s) var(--radius-s) 0;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .fold {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin: 14px 0 6px -4px;
    padding: 2px 6px 2px 4px;
    border: none;
    border-radius: var(--radius-s);
    background: none;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--text-3);
    cursor: pointer;
  }
  .fold:hover {
    color: var(--text);
  }
  .chev {
    display: inline-grid;
    transition: transform 0.15s var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .intro {
    color: var(--text-2);
    animation: fade 0.15s var(--ease);
  }
  .intro :global(.md) {
    color: var(--text-2);
  }

  .stepper {
    position: sticky;
    top: -16px;
    z-index: 3;
    display: flex;
    gap: 4px;
    margin: 18px -16px 0;
    padding: 8px 16px;
    background: var(--panel);
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
    container-type: inline-size;
  }
  .step {
    flex: 1 1 0;
    min-width: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 30px;
    padding: 0 6px;
    border: 1px solid transparent;
    border-radius: var(--radius-s);
    background: none;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-2);
    cursor: pointer;
    transition:
      background 0.15s var(--ease),
      border-color 0.15s var(--ease);
  }
  .step:hover:not(:disabled) {
    background: var(--panel-2);
  }
  .step:disabled {
    color: var(--text-3);
    cursor: not-allowed;
    opacity: 0.7;
  }
  .step.selected {
    background: var(--panel-2);
    border-color: var(--border-strong);
    color: var(--text);
    font-weight: 600;
  }
  .step-label .short {
    display: none;
  }
  @container (max-width: 400px) {
    .step-label .long {
      display: none;
    }
    .step-label .short {
      display: inline;
    }
  }
  .step-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .step-icon {
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    flex: none;
    color: var(--text-3);
  }
  .step.passed .step-icon {
    background: var(--ok);
    color: var(--panel);
  }
  .step.revealed .step-icon {
    color: var(--warn);
  }
  .pulse {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .stage {
    padding-top: 16px;
    animation: fade 0.18s var(--ease);
  }
  .stage-title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 10px;
  }
  .stage-title h2 {
    font-size: 16px;
  }
  .locked-note {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-3);
  }

  .hints,
  .walk,
  .solution {
    margin-top: 22px;
    padding-top: 16px;
    border-top: 1px solid var(--border);
  }
  .hints,
  .library {
    padding-top: 10px;
  }
  .library {
    margin-top: 10px;
    border-top: 1px solid var(--border);
  }
  .section-fold {
    display: flex;
    width: calc(100% + 4px);
    margin: 0 0 0 -4px;
    padding: 4px 6px 4px 4px;
  }
  .section-fold[aria-expanded='true'] {
    margin-bottom: 8px;
  }
  .fold-count {
    margin-left: auto;
    font-weight: 500;
    letter-spacing: 0.02em;
    text-transform: none;
    color: var(--text-3);
  }
  .library-note {
    margin-bottom: 10px;
    font-size: 12.5px;
    color: var(--text-3);
  }
  .library-list {
    margin: 0;
    animation: fade 0.15s var(--ease);
  }
  .library-list dt {
    margin-top: 10px;
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
  }
  .library-list dt:first-child {
    margin-top: 0;
  }
  .library-list dd {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    margin: 3px 0 0;
  }
  .library-list a {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 13px;
  }
  .walk > .eyebrow,
  .solution > .eyebrow {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 10px;
  }
  .walk > .eyebrow {
    color: var(--accent);
  }
  .hint {
    margin-bottom: 10px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-left: 2px solid var(--warn);
    border-radius: var(--radius-s);
    background: var(--panel-2);
    animation: rise 0.2s var(--ease);
  }
  .hint-tag {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    margin-bottom: 4px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--warn);
  }
  .hint-end {
    font-size: 12.5px;
    color: var(--text-3);
  }
  .giveup {
    margin-top: 10px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
  }
  .link-btn {
    padding: 0;
    border: none;
    background: none;
    font-size: 12.5px;
    color: var(--text-3);
    text-decoration: underline;
    text-decoration-color: var(--border-strong);
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .link-btn:hover {
    color: var(--err);
    text-decoration-color: currentColor;
  }

  .sol-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 8px;
  }
  .sol-tab {
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: var(--radius-s);
    background: none;
    font-size: 11.5px;
    color: var(--text-2);
    cursor: pointer;
  }
  .sol-tab:hover {
    background: var(--panel-2);
  }
  .sol-tab.selected {
    background: var(--panel-3);
    border-color: var(--border-strong);
    color: var(--text);
  }

  .ws {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px 10px 12px;
    border-top: 1px solid var(--border);
    background: color-mix(in srgb, var(--panel-2) 60%, var(--panel));
  }
  .ws-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .ws-path {
    flex: 1;
    min-width: 0;
    font-size: 11.5px;
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl; /* long paths: keep the challenge folder in view */
    text-align: left;
  }
</style>
