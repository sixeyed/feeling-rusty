<script lang="ts">
  import { afterUpdate, onDestroy, onMount, tick } from 'svelte';
  import { api, errorMessage } from '../lib/api';
  import { toast, toastError } from '../lib/stores';
  import type { TutorKind, TutorMessage } from '../lib/types';
  import Icon from './Icon.svelte';
  import Markdown from './Markdown.svelte';

  export let id: string;
  export let available: boolean;
  export let reason: string | null = null;
  /** Review is offered once the core stage is done. */
  export let canReview = false;
  /** True while a reply is streaming (bindable). */
  export let busy = false;

  interface Entry extends TutorMessage {
    attachment?: string | null;
    error?: boolean;
  }

  const SUGGESTIONS = ['Where should I start?', 'Explain the brief another way', 'What is the failing test checking?'];

  let entries: Entry[] = [];
  let loadingHistory = true;
  let draft = '';
  let streamText = '';
  let shownStream = '';
  let toolLine: string | null = null;
  let flash = false;
  let scroller: HTMLDivElement;
  let input: HTMLTextAreaElement;
  let pinned = true;
  let abort: AbortController | null = null;
  let frame = 0;
  let destroyed = false;

  async function loadHistory() {
    loadingHistory = true;
    try {
      entries = await api.tutorHistory(id);
    } catch (e) {
      if (available) toastError(e, 'Couldn’t load the tutor conversation');
    } finally {
      loadingHistory = false;
      pinned = true;
    }
  }

  function describeTool(name: string, detail: string): string {
    const n = name.toLowerCase();
    if (n === 'read') return `reading ${detail || 'a file'}…`;
    if (n === 'grep') return `searching for ${detail || 'a pattern'}…`;
    if (n === 'glob') return `looking for ${detail || 'files'}…`;
    if (n === 'ls') return `listing ${detail || 'the workspace'}…`;
    return `${name}${detail ? ' ' + detail : ''}…`;
  }

  // Re-rendering markdown on every chunk is wasteful; once per frame is plenty.
  function queueRender() {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      shownStream = streamText;
    });
  }

  /** Send a message to the tutor. Returns false if it couldn't be sent. */
  export async function send(kind: TutorKind, message: string, attachment: string | null = null): Promise<boolean> {
    const text = message.trim();
    if (!text) return false;
    if (!available) {
      toast('The tutor is unavailable.', 'error');
      return false;
    }
    if (busy) {
      toast('The tutor is still replying. Try again in a moment.', 'info');
      return false;
    }
    busy = true;
    streamText = '';
    shownStream = '';
    toolLine = null;
    pinned = true;
    entries = [...entries, { role: 'user', kind, text, attachment }];
    abort = new AbortController();
    let settled = false;
    const fail = (msg: string) => {
      if (settled) return;
      settled = true;
      const partial = streamText.trim();
      if (partial) entries = [...entries, { role: 'assistant', kind, text: streamText }];
      entries = [...entries, { role: 'assistant', kind, text: msg, error: true }];
    };
    try {
      await api.tutorSend(
        id,
        { message: text, kind, attachment },
        {
          delta(chunk) {
            streamText += chunk;
            toolLine = null;
            queueRender();
          },
          tool(name, detail) {
            toolLine = describeTool(name, detail);
          },
          done(full) {
            if (settled) return;
            settled = true;
            entries = [...entries, { role: 'assistant', kind, text: full || streamText }];
          },
          error: fail,
        },
        abort.signal,
      );
    } catch (e) {
      if (!(e instanceof DOMException && e.name === 'AbortError')) fail(errorMessage(e));
    } finally {
      if (!destroyed) {
        busy = false;
        streamText = '';
        shownStream = '';
        toolLine = null;
        abort = null;
        const focused = document.activeElement;
        if (!focused || focused === document.body || focused === scroller) {
          await tick();
          input?.focus({ preventScroll: true });
        }
      }
    }
    return true;
  }

  /** Bring the panel to the learner's attention (used by Explain). */
  export async function attention() {
    flash = true;
    setTimeout(() => (flash = false), 1100);
    await tick();
    // The input is disabled while a reply streams, so focus the conversation
    // itself; focus moves to the input when the reply is finished.
    if (busy || !input) scroller?.focus({ preventScroll: true });
    else input.focus({ preventScroll: true });
  }

  async function submit() {
    const text = draft;
    if (!text.trim() || busy) return;
    draft = '';
    await tick();
    autosize();
    await send('chat', text);
  }

  function keydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      submit();
    }
  }

  function autosize() {
    if (!input) return;
    input.style.height = 'auto';
    input.style.height = Math.min(input.scrollHeight, 160) + 'px';
  }

  async function clear() {
    if (busy) return;
    try {
      await api.tutorClear(id);
      entries = [];
      input?.focus();
    } catch (e) {
      toastError(e, 'Couldn’t start a new conversation');
    }
  }

  function onScroll() {
    pinned = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 60;
  }

  afterUpdate(() => {
    if (pinned && scroller) scroller.scrollTop = scroller.scrollHeight;
  });

  onMount(loadHistory);
  onDestroy(() => {
    destroyed = true;
    abort?.abort();
    if (frame) cancelAnimationFrame(frame);
  });
</script>

<section class="panel tutor" class:flash aria-label="Tutor">
  <header class="panel-head">
    <span class="panel-title"><Icon name="spark" size={14} /> Tutor</span>
    <span class="panel-spacer"></span>
    {#if available && canReview}
      <button class="btn small" on:click={() => send('review', 'Review my solution')} disabled={busy} title="Ask for an idiomatic-Rust review of your code">
        Review my solution
      </button>
    {/if}
    {#if available && entries.length > 0}
      <button class="btn ghost icon small" on:click={clear} disabled={busy} title="New conversation" aria-label="New conversation">
        <Icon name="plus" size={14} />
      </button>
    {/if}
  </header>

  <div class="panel-body" bind:this={scroller} on:scroll={onScroll} tabindex="-1">
    {#if !available}
      <div class="unavailable">
        <span class="un-icon"><Icon name="spark" size={20} /></span>
        <h3>The tutor is switched off</h3>
        <p class="reason">{reason ?? 'Claude Code was not found on your PATH.'}</p>
        <p>The tutor runs on Claude Code. To enable it:</p>
        <ol>
          <li>Install Claude Code.</li>
          <li>Run <code>claude</code> in a terminal and sign in.</li>
          <li>Restart <code>rusty</code>.</li>
        </ol>
        <p>
          In the container, Claude Code is already installed: run <code>claude setup-token</code> on a machine where you're signed in,
          and pass the token to the container as <code>CLAUDE_CODE_OAUTH_TOKEN</code>.
        </p>
        <p class="dim">Everything else works without it: checks, hints and walkthroughs.</p>
      </div>
    {:else if loadingHistory}
      <div class="center-state"><span class="spinner"></span></div>
    {:else if entries.length === 0 && !busy}
      <div class="empty">
        <p class="empty-title">Stuck, or curious?</p>
        <p>
          The tutor can read your workspace and the latest check. It coaches rather than hands over the answer, so tell it what
          you’ve tried.
        </p>
        <div class="chips">
          {#each SUGGESTIONS as s}
            <button class="chip" on:click={() => send('chat', s)}>{s}</button>
          {/each}
        </div>
      </div>
    {:else}
      <ol class="thread">
        {#each entries as m, i (i)}
          <li class="msg {m.role}" class:error={m.error}>
            {#if m.role === 'user'}
              <div class="bubble">
                {#if m.kind !== 'chat'}
                  <span class="kind-tag">{m.kind === 'explain' ? 'Explain' : 'Review'}</span>
                {/if}
                <p class="user-text">{m.text}</p>
                {#if m.attachment}
                  <details class="attach">
                    <summary>Attached output</summary>
                    <pre>{m.attachment}</pre>
                  </details>
                {/if}
              </div>
            {:else if m.error}
              <div class="err-line"><Icon name="alert" size={14} /> <span>{m.text}</span></div>
            {:else}
              <Markdown source={m.text} />
            {/if}
          </li>
        {/each}
        {#if busy}
          <li class="msg assistant live" aria-live="polite">
            {#if shownStream}
              <Markdown source={shownStream} />
            {/if}
            <div class="status-line">
              <span class="typing"><i></i><i></i><i></i></span>
              <span class="mono">{toolLine ?? (shownStream ? '' : 'thinking…')}</span>
            </div>
          </li>
        {/if}
      </ol>
    {/if}
  </div>

  {#if available}
    <form class="composer" on:submit|preventDefault={submit}>
      <textarea
        bind:this={input}
        bind:value={draft}
        on:keydown={keydown}
        on:input={autosize}
        rows="1"
        placeholder={busy ? 'The tutor is replying…' : 'Ask the tutor…'}
        aria-label="Message the tutor"
        disabled={busy}
      ></textarea>
      <button class="btn primary icon" type="submit" disabled={busy || !draft.trim()} title="Send (Enter)" aria-label="Send">
        {#if busy}<span class="spinner"></span>{:else}<Icon name="send" size={15} />{/if}
      </button>
    </form>
    <p class="composer-hint">Enter to send · Shift+Enter for a new line</p>
  {/if}
</section>

<style>
  .tutor.flash {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .panel-body {
    padding: 14px;
  }
  .thread {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .msg {
    min-width: 0;
    animation: rise 0.2s var(--ease);
  }
  .msg.user {
    display: flex;
    justify-content: flex-end;
  }
  .bubble {
    max-width: 92%;
    min-width: 0;
    padding: 8px 12px;
    border-radius: 12px 12px 3px 12px;
    background: var(--panel-3);
    border: 1px solid var(--border);
  }
  .user-text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .kind-tag {
    display: block;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .attach {
    margin-top: 6px;
    font-size: 12px;
    color: var(--text-3);
  }
  .attach summary {
    cursor: pointer;
  }
  .attach pre {
    margin: 6px 0 2px;
    padding: 8px;
    max-height: 180px;
    overflow: auto;
    border-radius: var(--radius-s);
    background: var(--code-bg);
    color: var(--text-2);
    font-size: 11.5px;
    white-space: pre;
  }
  .msg.assistant {
    padding-left: 12px;
    border-left: 2px solid var(--accent-line);
  }
  .msg.assistant.error {
    border-left-color: var(--err);
  }
  .err-line {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    color: var(--err);
    font-size: 13px;
  }
  .err-line :global(svg) {
    margin-top: 3px;
  }
  .status-line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 20px;
    margin-top: 4px;
    font-size: 11.5px;
    color: var(--text-3);
  }
  .typing {
    display: inline-flex;
    gap: 3px;
  }
  .typing i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--accent);
    animation: blink 1.1s infinite both;
  }
  .typing i:nth-child(2) {
    animation-delay: 0.15s;
  }
  .typing i:nth-child(3) {
    animation-delay: 0.3s;
  }
  @keyframes blink {
    0%,
    80%,
    100% {
      opacity: 0.25;
    }
    40% {
      opacity: 1;
    }
  }

  .empty {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 18px 6px;
    color: var(--text-2);
    font-size: 13.5px;
  }
  .empty-title {
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 550;
    color: var(--text);
  }
  .chips {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin-top: 8px;
  }
  .chip {
    padding: 5px 11px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    font-size: 12.5px;
    color: var(--text-2);
    cursor: pointer;
    text-align: left;
    transition:
      border-color 0.15s var(--ease),
      color 0.15s var(--ease);
  }
  .chip:hover {
    border-color: var(--accent);
    color: var(--text);
  }

  .unavailable {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 6px;
    font-size: 13.5px;
    color: var(--text-2);
  }
  .unavailable h3 {
    font-size: 15px;
    color: var(--text);
  }
  .un-icon {
    color: var(--text-3);
  }
  .reason {
    padding: 8px 10px;
    border-left: 2px solid var(--warn);
    background: var(--warn-soft);
    border-radius: 0 var(--radius-s) var(--radius-s) 0;
    color: var(--text);
  }
  .unavailable ol {
    margin: 0;
    padding-left: 1.3em;
  }
  .unavailable code {
    padding: 0.1em 0.35em;
    border-radius: 4px;
    background: var(--panel-3);
  }
  .dim {
    color: var(--text-3);
    font-size: 12.5px;
  }

  .composer {
    flex: none;
    display: flex;
    align-items: flex-end;
    gap: 8px;
    margin: 0 10px;
    padding: 6px 6px 6px 12px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: var(--panel-2);
    transition: border-color 0.15s var(--ease);
  }
  .composer:focus-within {
    border-color: var(--accent);
  }
  textarea {
    flex: 1;
    min-width: 0;
    max-height: 160px;
    padding: 5px 0;
    border: none;
    outline: none;
    resize: none;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 13.5px;
    line-height: 1.45;
  }
  textarea::placeholder {
    color: var(--text-3);
  }
  .composer-hint {
    flex: none;
    margin: 4px 12px 8px;
    font-size: 10.5px;
    color: var(--text-3);
    text-align: right;
  }
</style>
