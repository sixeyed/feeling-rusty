<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { Annotation, EditorState, Transaction, type Extension, type Text } from '@codemirror/state';
  import {
    EditorView,
    drawSelection,
    highlightActiveLine,
    highlightActiveLineGutter,
    highlightSpecialChars,
    keymap,
    lineNumbers,
    type ViewUpdate,
  } from '@codemirror/view';
  import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
  import {
    HighlightStyle,
    StreamLanguage,
    bracketMatching,
    indentOnInput,
    indentUnit,
    syntaxHighlighting,
  } from '@codemirror/language';
  import { closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
  import { highlightSelectionMatches, searchKeymap } from '@codemirror/search';
  import { rust } from '@codemirror/lang-rust';
  import { markdown } from '@codemirror/lang-markdown';
  import { toml } from '@codemirror/legacy-modes/mode/toml';
  import { tags as t } from '@lezer/highlight';
  import { ApiError, api, errorMessage } from '../lib/api';
  import { loadSetting, saveSetting, toastError } from '../lib/stores';
  import Icon from './Icon.svelte';

  export let id: string;

  const AUTOSAVE_MS = 800;

  interface Buffer {
    path: string;
    state: EditorState;
    /** Content we believe is on disk. */
    saved: string;
    dirty: boolean;
    saving: boolean;
    /** Content of an in-flight save, so its own `files` event isn't mistaken for an outside edit. */
    pending: string | null;
    /** Disk content that differs from unsaved edits; set until the learner picks a side. */
    conflict: string | null;
    timer: ReturnType<typeof setTimeout> | undefined;
  }

  let host: HTMLDivElement;
  let view: EditorView | null = null;
  let files: string[] = [];
  let filesLoaded = false;
  let listError: string | null = null;
  let active: string | null = null;
  let opening: string | null = null;
  let showFiles = loadSetting<boolean>('editor.files', true);
  let cursor = { line: 1, col: 1 };
  let destroyed = false;

  const buffers = new Map<string, Buffer>();
  // Svelte can't see Map mutations; bump this to re-render buffer-derived UI.
  let rev = 0;
  const touch = () => (rev += 1);

  // New file form. `newExisting` is set when the path is taken, to offer opening it.
  let newOpen = false;
  let newPath = '';
  let newError: string | null = null;
  let newExisting: string | null = null;
  let newBusy = false;
  let newInput: HTMLInputElement;
  let newButton: HTMLButtonElement;
  /** Files this page just created: a list fetched before they existed mustn't close them. */
  const created = new Set<string>();

  /** Marks changes that came from disk rather than from typing. */
  const fromDisk = Annotation.define<boolean>();

  // ---- CodeMirror setup ---------------------------------------------------

  const editorTheme = EditorView.theme({
    '&': { height: '100%', fontSize: '13px', color: 'var(--text)', backgroundColor: 'transparent' },
    '&.cm-focused': { outline: 'none' },
    '.cm-scroller': { fontFamily: 'var(--font-mono)', lineHeight: '1.62', fontVariantLigatures: 'none' },
    '.cm-content': { caretColor: 'var(--accent)', padding: '10px 0 40px' },
    '.cm-line': { padding: '0 14px 0 6px' },
    '.cm-gutters': { backgroundColor: 'transparent', color: 'var(--text-3)', border: 'none', paddingLeft: '4px' },
    '.cm-lineNumbers .cm-gutterElement': { padding: '0 8px 0 8px', minWidth: '32px', fontSize: '12px' },
    '.cm-activeLine': { backgroundColor: 'color-mix(in srgb, var(--text) 4.5%, transparent)' },
    '.cm-activeLineGutter': { backgroundColor: 'transparent', color: 'var(--text)' },
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: 'var(--accent)', borderLeftWidth: '2px' },
    '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection':
      { backgroundColor: 'var(--selection)' },
    '.cm-selectionMatch': { backgroundColor: 'color-mix(in srgb, var(--info) 22%, transparent)' },
    '&.cm-focused .cm-matchingBracket': {
      backgroundColor: 'color-mix(in srgb, var(--accent) 22%, transparent)',
      outline: '1px solid var(--accent-line)',
    },
    '&.cm-focused .cm-nonmatchingBracket': { backgroundColor: 'var(--err-soft)' },
    '.cm-searchMatch': { backgroundColor: 'color-mix(in srgb, var(--warn) 30%, transparent)' },
    '.cm-searchMatch.cm-searchMatch-selected': { backgroundColor: 'color-mix(in srgb, var(--accent) 45%, transparent)' },
    '.cm-panels': { backgroundColor: 'var(--panel-2)', color: 'var(--text)', fontFamily: 'var(--font-ui)' },
    '.cm-panels.cm-panels-bottom': { borderTop: '1px solid var(--border)' },
    '.cm-panels.cm-panels-top': { borderBottom: '1px solid var(--border)' },
    '.cm-textfield': {
      backgroundColor: 'var(--panel)',
      color: 'var(--text)',
      border: '1px solid var(--border-strong)',
      borderRadius: '4px',
    },
    '.cm-button': {
      backgroundImage: 'none',
      backgroundColor: 'var(--panel-3)',
      color: 'var(--text)',
      border: '1px solid var(--border-strong)',
      borderRadius: '4px',
    },
    '.cm-panel.cm-search label': { color: 'var(--text-2)' },
    '.cm-panel.cm-search [name=close]': { color: 'var(--text-2)', cursor: 'pointer' },
    '.cm-tooltip': { backgroundColor: 'var(--panel-2)', color: 'var(--text)', border: '1px solid var(--border-strong)' },
  });

  // Colours come from the same CSS variables as rendered code blocks, so the
  // editor follows the theme toggle without being rebuilt.
  const highlightStyle = HighlightStyle.define([
    { tag: [t.keyword, t.modifier, t.controlKeyword, t.operatorKeyword, t.definitionKeyword, t.moduleKeyword], color: 'var(--syn-keyword)' },
    { tag: [t.string, t.character, t.special(t.string), t.regexp, t.escape], color: 'var(--syn-string)' },
    { tag: [t.comment, t.lineComment, t.blockComment, t.docComment], color: 'var(--syn-comment)', fontStyle: 'italic' },
    { tag: [t.function(t.variableName), t.function(t.propertyName), t.definition(t.function(t.variableName))], color: 'var(--syn-fn)' },
    { tag: [t.typeName, t.className, t.namespace, t.standard(t.typeName)], color: 'var(--syn-type)' },
    { tag: [t.number, t.bool, t.atom, t.null], color: 'var(--syn-number)' },
    { tag: [t.macroName, t.special(t.variableName), t.labelName, t.self], color: 'var(--syn-macro)' },
    { tag: [t.meta, t.attributeName, t.annotation, t.processingInstruction], color: 'var(--syn-attr)' },
    { tag: [t.punctuation, t.bracket, t.operator, t.separator], color: 'var(--syn-punct)' },
    { tag: [t.propertyName, t.definition(t.propertyName)], color: 'var(--syn-type)' },
    { tag: t.heading, color: 'var(--syn-fn)', fontWeight: '600' },
    { tag: t.strong, fontWeight: '600' },
    { tag: t.emphasis, fontStyle: 'italic' },
    { tag: [t.link, t.url], color: 'var(--info)' },
    { tag: t.monospace, color: 'var(--syn-string)' },
    { tag: t.invalid, color: 'var(--err)' },
  ]);

  function languageFor(path: string): Extension {
    const ext = path.slice(path.lastIndexOf('.') + 1).toLowerCase();
    if (ext === 'rs') return rust();
    if (ext === 'toml' || ext === 'lock') return StreamLanguage.define(toml);
    if (ext === 'md' || ext === 'markdown') return markdown();
    return [];
  }

  const baseExtensions: Extension = [
    lineNumbers(),
    highlightActiveLineGutter(),
    highlightSpecialChars(),
    history(),
    drawSelection(),
    indentOnInput(),
    bracketMatching(),
    closeBrackets(),
    highlightActiveLine(),
    highlightSelectionMatches(),
    indentUnit.of('    '),
    EditorState.tabSize.of(4),
    syntaxHighlighting(highlightStyle),
    editorTheme,
    keymap.of([
      {
        key: 'Mod-s',
        preventDefault: true,
        run: () => {
          saveActive();
          return true;
        },
      },
      ...closeBracketsKeymap,
      ...defaultKeymap,
      ...searchKeymap,
      ...historyKeymap,
      indentWithTab,
    ]),
  ];

  function makeState(path: string, content: string): EditorState {
    return EditorState.create({
      doc: content,
      extensions: [baseExtensions, languageFor(path), EditorView.updateListener.of((u) => onUpdate(path, u))],
    });
  }

  function onUpdate(path: string, u: ViewUpdate) {
    const buf = buffers.get(path);
    if (!buf) return;
    buf.state = u.state;
    if (u.selectionSet || u.docChanged) {
      const head = u.state.selection.main.head;
      const line = u.state.doc.lineAt(head);
      cursor = { line: line.number, col: head - line.from + 1 };
    }
    if (!u.docChanged) return;
    const typed = u.transactions.some((tr) => tr.docChanged && !tr.annotation(fromDisk));
    if (!typed) return;
    buf.dirty = true;
    touch();
    scheduleSave(buf);
  }

  // ---- buffers --------------------------------------------------------------

  function docOf(buf: Buffer): Text {
    return view && active === buf.path ? view.state.doc : buf.state.doc;
  }

  function scheduleSave(buf: Buffer) {
    clearTimeout(buf.timer);
    buf.timer = setTimeout(() => save(buf), AUTOSAVE_MS);
  }

  async function save(buf: Buffer, force = false): Promise<void> {
    clearTimeout(buf.timer);
    if (buffers.get(buf.path) !== buf || !buf.dirty) return;
    if (buf.conflict !== null && !force) return; // don't overwrite an outside edit silently
    if (buf.saving) {
      scheduleSave(buf);
      return;
    }
    const content = docOf(buf).toString();
    if (content === buf.saved && buf.conflict === null) {
      buf.dirty = false;
      touch();
      return;
    }
    buf.saving = true;
    buf.pending = content;
    buf.conflict = null;
    touch();
    try {
      await api.writeFile(id, buf.path, content);
      buf.saved = content;
      buf.dirty = docOf(buf).toString() !== content;
    } catch (e) {
      if (!destroyed) toastError(e, `Couldn’t save ${buf.path}`);
    } finally {
      buf.saving = false;
      buf.pending = null;
      touch();
    }
    // Typed during the save: the keystroke already scheduled another one.
  }

  function saveActive() {
    const buf = active ? buffers.get(active) : undefined;
    if (buf) save(buf);
  }

  /** Replace a buffer's text with what's on disk, touching only the part that differs. */
  function applyFromDisk(buf: Buffer, content: string) {
    const doc = docOf(buf);
    const old = doc.toString();
    buf.saved = content;
    buf.dirty = false;
    buf.conflict = null;
    clearTimeout(buf.timer);
    if (old !== content) {
      let start = 0;
      const max = Math.min(old.length, content.length);
      while (start < max && old.charCodeAt(start) === content.charCodeAt(start)) start++;
      let endOld = old.length;
      let endNew = content.length;
      while (endOld > start && endNew > start && old.charCodeAt(endOld - 1) === content.charCodeAt(endNew - 1)) {
        endOld--;
        endNew--;
      }
      const spec = {
        changes: { from: start, to: endOld, insert: content.slice(start, endNew) },
        annotations: [fromDisk.of(true), Transaction.addToHistory.of(false)],
      };
      if (view && active === buf.path) view.dispatch(spec);
      else buf.state = buf.state.update(spec).state;
    }
    touch();
  }

  async function syncFromDisk(buf: Buffer) {
    let content: string;
    try {
      content = (await api.readFile(id, buf.path)).content;
    } catch {
      return; // deleted or unreadable; the file list refresh deals with it
    }
    if (destroyed || buffers.get(buf.path) !== buf) return;
    if (content === buf.pending) return; // our own save
    if (content === buf.saved) {
      if (buf.conflict !== null) {
        buf.conflict = null;
        touch();
      }
      return;
    }
    if (!buf.dirty && !buf.saving) applyFromDisk(buf, content);
    else {
      buf.conflict = content;
      clearTimeout(buf.timer);
      touch();
    }
  }

  function defaultFile(): string | null {
    const last = loadSetting<string | null>(`file.${id}`, null);
    if (last && files.includes(last)) return last;
    if (files.includes('src/lib.rs')) return 'src/lib.rs';
    if (files.includes('src/main.rs')) return 'src/main.rs';
    return files[0] ?? null;
  }

  async function refreshList(): Promise<void> {
    try {
      const next = await api.files(id);
      if (destroyed) return;
      files = next;
      filesLoaded = true;
      listError = null;
    } catch (e) {
      if (destroyed) return;
      if (!filesLoaded) listError = e instanceof Error ? e.message : String(e);
      else toastError(e, 'Couldn’t refresh the file list');
      return;
    }
    for (const p of created) if (files.includes(p)) created.delete(p);
    // Drop clean buffers whose file has gone.
    for (const buf of [...buffers.values()]) {
      if (!files.includes(buf.path) && !created.has(buf.path) && !buf.dirty && !buf.saving) {
        clearTimeout(buf.timer);
        buffers.delete(buf.path);
        if (active === buf.path) active = null;
      }
    }
    touch();
    if (active === null && opening === null) {
      const first = defaultFile();
      if (first) await openFile(first);
      else view?.setState(EditorState.create({ doc: '', extensions: [baseExtensions, EditorState.readOnly.of(true)] }));
    }
  }

  async function openFile(path: string): Promise<void> {
    if (path === active || !view) return;
    let buf = buffers.get(path);
    if (!buf) {
      opening = path;
      try {
        const { content } = await api.readFile(id, path);
        if (destroyed || opening !== path) return;
        buf = buffers.get(path);
        if (!buf) {
          buf = {
            path,
            state: makeState(path, content),
            saved: content,
            dirty: false,
            saving: false,
            pending: null,
            conflict: null,
            timer: undefined,
          };
          buffers.set(path, buf);
        }
      } catch (e) {
        if (!destroyed) toastError(e, `Couldn’t open ${path}`);
        return;
      } finally {
        if (opening === path) opening = null;
      }
    }
    const current = active ? buffers.get(active) : undefined;
    if (current) current.state = view.state;
    active = path;
    view.setState(buf.state);
    const head = buf.state.selection.main.head;
    const line = buf.state.doc.lineAt(head);
    cursor = { line: line.number, col: head - line.from + 1 };
    saveSetting(`file.${id}`, path);
    touch();
  }

  function matches(paths: string[], path: string): boolean {
    if (paths.length === 0) return true;
    return paths.some((p) => {
      const n = p.replace(/\\/g, '/');
      return n === path || n.endsWith('/' + path);
    });
  }

  /** Called for SSE `files` events: refresh the list and reload clean buffers. */
  export async function filesChanged(paths: string[] = []): Promise<void> {
    await refreshList();
    await Promise.all([...buffers.values()].filter((b) => matches(paths, b.path)).map(syncFromDisk));
  }

  export function focus(): void {
    view?.focus();
  }

  function keepMine(buf: Buffer) {
    save(buf, true);
  }

  function takeTheirs(buf: Buffer) {
    if (buf.conflict !== null) applyFromDisk(buf, buf.conflict);
  }

  /** Best-effort flush when leaving: the learner's last keystrokes shouldn't be lost. */
  function flush(keepalive: boolean) {
    for (const buf of buffers.values()) {
      clearTimeout(buf.timer);
      if (!buf.dirty || buf.conflict !== null) continue;
      const content = docOf(buf).toString();
      if (content === buf.saved || content === buf.pending) continue;
      buf.pending = content;
      api
        .writeFile(id, buf.path, content, keepalive && content.length < 30000)
        .then(() => {
          buf.saved = content;
          buf.dirty = docOf(buf).toString() !== content;
          if (!destroyed) touch();
        })
        .catch(() => {})
        .finally(() => {
          buf.pending = null;
        });
    }
  }

  function windowKeydown(e: KeyboardEvent) {
    // Catch Cmd/Ctrl+S anywhere on the page so the browser's save dialog never opens.
    if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === 's') {
      e.preventDefault();
      saveActive();
    }
  }

  // ---- new file -------------------------------------------------------------

  // Keyed in lower case: the engine refuses these names in any letter case.
  const RESERVED = new Map<string, string>([
    ['target', 'Nothing under target/: that’s cargo’s build output.'],
    ['.git', 'Nothing under .git/: that’s git’s own folder.'],
    ['cargo.lock', 'Cargo.lock is written by cargo, not edited here.'],
    ['.ds_store', '.DS_Store is ignored by the app.'],
  ]);

  /**
   * A name as a lenient filesystem might read it: without the characters HFS+
   * ignores, the trailing dots and spaces Windows drops, or a `:stream`, and case
   * folded beyond ASCII. The engine refuses these spellings of the reserved names.
   */
  function asFilesystemSees(name: string): string {
    return name
      .replace(/[\u200c-\u200f\u202a-\u202e\u206a-\u206f\ufeff]/g, '')
      .split(':')[0]
      .replace(/[. ]+$/, '')
      .toUpperCase()
      .toLowerCase();
  }

  // The engine's SHORT_NAMES: each reserved name's 8.3 stem, and the extension kept.
  const SHORT_NAMES: [string, string][] = [
    ['git', ''],
    ['target', ''],
    ['cargo', 'loc'],
    ['ds_sto', ''],
  ];

  /** GIT~1, CARGO~1.LOC, or the hashed GI7EBA~1 form; `notes~1.md` is just a name. */
  function isShortNameOfReserved(name: string): boolean {
    const m = /^([^~]*)~([1-9][0-9]*)(.*)$/.exec(name.toLowerCase().replace(/[. ]+$/, ''));
    if (!m) return false;
    const [, stem, num, rest] = m;
    return SHORT_NAMES.some(([short, ext]) => {
      const plain = stem === short;
      // Git's eight-character window: GI7EBA~1, or GI7EB~12 with a longer number.
      const hashed =
        stem.length + 1 + num.length === 8 && stem.startsWith(short.slice(0, 2)) && /^[0-9a-f]{0,4}$/.test(stem.slice(2));
      return (plain || hashed) && (rest === '' || (ext !== '' && rest === '.' + ext));
    });
  }

  /** What's wrong with a new file's path, checked before sending. Agrees with the engine's `safe_join`. */
  function pathProblem(path: string): string | null {
    if (path === '') return 'Type a path, like tests/stamps.rs.';
    if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return 'The path has a control character in it, such as a tab or line break.';
    if (path.includes('\\')) return 'Use / between folders, not \\.';
    if (path.startsWith('/') || /^[A-Za-z]:/.test(path)) return 'Use a path inside the challenge folder, not an absolute one.';
    if (path.endsWith('/')) return 'That’s a folder. Add a file name after the /.';
    const parts = path.split('/');
    if (parts.includes('..')) return 'The path can’t use .. to leave the challenge folder.';
    if (parts.includes('.')) return 'Leave out the ./ part: paths start at the challenge folder.';
    if (parts.includes('')) return 'The path has an empty folder name in it (two / in a row).';
    const reserved = parts.map((p) => RESERVED.get(asFilesystemSees(p))).find((m) => m !== undefined);
    if (reserved) return reserved;
    if (parts.some((p) => p.includes(':'))) return 'A name can’t contain a colon.';
    if (parts.some((p) => /[. ]$/.test(p))) return 'A name can’t end in a dot or a space.';
    const short = parts.find(isShortNameOfReserved);
    if (short) return `${short} is a name Windows can give .git, target, Cargo.lock or .DS_Store.`;
    if (files.some((f) => f.startsWith(path + '/'))) return `${path} is a folder. Add a file name after it.`;
    for (let i = path.indexOf('/'); i !== -1; i = path.indexOf('/', i + 1)) {
      const parent = path.slice(0, i);
      if (files.includes(parent)) return `${parent} is a file, so it can’t hold other files.`;
    }
    return null;
  }

  async function openNew() {
    if (!newOpen) {
      newOpen = true;
      newPath = '';
      newError = null;
      newExisting = null;
    }
    await tick();
    newInput?.focus();
  }

  async function cancelNew() {
    newOpen = false;
    await tick();
    newButton?.focus();
  }

  function taken(path: string) {
    newExisting = path;
    newError = `${path} already exists.`;
  }

  async function createNew() {
    if (newBusy) return;
    // Typing clears newExisting, so it still names the path in the field: Enter opens it.
    if (newExisting) return openExisting();
    const path = newPath.trim();
    newExisting = null;
    newError = pathProblem(path);
    if (newError) return;
    if (files.includes(path)) return taken(path);
    newBusy = true;
    let failed = false;
    try {
      await api.createFile(id, path, '');
    } catch (e) {
      failed = true;
      if (destroyed) return;
      // The list can be behind: the file may have been made outside the page since.
      if (e instanceof ApiError && e.status === 409) await refreshList();
      if (files.includes(path)) taken(path);
      else newError = `Couldn’t create ${path}: ${errorMessage(e)}`;
    } finally {
      newBusy = false;
    }
    if (failed) {
      // The field was disabled while busy, which took focus away from it.
      await tick();
      newInput?.focus();
      return;
    }
    created.add(path);
    newOpen = false;
    await refreshList();
    await openFile(path);
    view?.focus();
  }

  async function openExisting() {
    const path = newExisting;
    if (!path) return;
    newOpen = false;
    await openFile(path);
    view?.focus();
  }

  /** From the header: works even while the file list is hidden. */
  function newFromHeader() {
    if (!showFiles) toggleFiles();
    openNew();
  }

  function newKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      cancelNew();
    }
  }

  function toggleFiles() {
    showFiles = !showFiles;
    saveSetting('editor.files', showFiles);
  }

  onMount(() => {
    view = new EditorView({
      parent: host,
      state: EditorState.create({ doc: '', extensions: [baseExtensions, EditorState.readOnly.of(true)] }),
    });
    refreshList();
    const onHide = () => {
      if (document.visibilityState === 'hidden') flush(true);
    };
    const onPageHide = () => flush(true);
    document.addEventListener('visibilitychange', onHide);
    window.addEventListener('pagehide', onPageHide);
    return () => {
      const current = active ? buffers.get(active) : undefined;
      if (current && view) current.state = view.state;
      active = null; // docOf() must read from buffer state once the view is gone
      flush(true);
      destroyed = true;
      document.removeEventListener('visibilitychange', onHide);
      window.removeEventListener('pagehide', onPageHide);
      view?.destroy();
      view = null;
    };
  });

  function split(path: string): [string, string] {
    const i = path.lastIndexOf('/');
    return i === -1 ? ['', path] : [path.slice(0, i + 1), path.slice(i + 1)];
  }

  // `_rev` is only there so these re-run when a buffer is mutated in place.
  const bufferFor = (path: string | null, _rev: number) => (path ? buffers.get(path) : undefined);
  const dirtySet = (_rev: number) => new Set([...buffers.values()].filter((b) => b.dirty).map((b) => b.path));
  $: activeBuf = bufferFor(active, rev);
  $: dirtyPaths = dirtySet(rev);
  $: saveLabel = !activeBuf
    ? ''
    : activeBuf.conflict !== null
      ? 'Changed on disk'
      : activeBuf.saving
        ? 'Saving…'
        : activeBuf.dirty
          ? 'Unsaved'
          : 'Saved';
</script>

<svelte:window on:keydown={windowKeydown} />

<section class="panel editor" aria-label="Editor">
  <header class="panel-head">
    <button
      class="btn ghost icon small"
      on:click={toggleFiles}
      aria-pressed={showFiles}
      title={showFiles ? 'Hide file list' : 'Show file list'}
      aria-label={showFiles ? 'Hide file list' : 'Show file list'}
    >
      <Icon name="sidebar" size={14} />
    </button>
    <button
      class="btn ghost icon small"
      on:click={newFromHeader}
      disabled={!filesLoaded || listError !== null}
      title="New file"
      aria-label="New file"
    >
      <Icon name="plus" size={14} />
    </button>
    <span class="panel-title"><Icon name="code" size={14} /> Editor</span>
    {#if active}
      {@const [dir, name] = split(active)}
      <span class="path mono" title={active}><span class="dir">{dir}</span>{name}</span>
    {/if}
    <span class="panel-spacer"></span>
    {#if activeBuf}
      <span
        class="save-state"
        class:dirty={activeBuf.dirty && !activeBuf.saving}
        class:conflict={activeBuf.conflict !== null}
        aria-live="polite"
      >
        <span class="save-dot"></span>{saveLabel}
      </span>
      <span class="pos mono" aria-hidden="true">{cursor.line}:{cursor.col}</span>
    {/if}
  </header>

  <div class="body">
    {#if showFiles}
      <nav class="files" aria-label="Workspace files">
        {#if listError}
          <p class="files-msg">{listError}</p>
          <button class="btn small" on:click={refreshList}>Retry</button>
        {:else if !filesLoaded}
          <p class="files-msg"><span class="spinner"></span></p>
        {:else if files.length === 0}
          <p class="files-msg">No files yet</p>
        {/if}
        {#if filesLoaded && !listError}
          {#if newOpen}
            <form class="new-file" on:submit|preventDefault={createNew}>
              <input
                class="mono"
                bind:this={newInput}
                bind:value={newPath}
                on:input={() => ((newError = null), (newExisting = null))}
                on:keydown={newKeydown}
                placeholder="tests/new.rs"
                aria-label="New file path, relative to the challenge folder"
                aria-invalid={newError !== null}
                aria-describedby={newError ? 'new-file-msg' : undefined}
                autocomplete="off"
                autocapitalize="off"
                spellcheck="false"
                disabled={newBusy}
              />
              {#if newError}
                <p class="new-msg" id="new-file-msg" role="alert">{newError}</p>
              {/if}
              <div class="new-actions">
                {#if newExisting}
                  <button class="btn small" type="button" on:click={openExisting}>Open it</button>
                {:else}
                  <button class="btn small" type="submit" disabled={newBusy}>Create</button>
                {/if}
                <button class="btn ghost small" type="button" on:click={cancelNew}>Cancel</button>
              </div>
            </form>
          {:else}
            <button class="file new" bind:this={newButton} on:click={openNew} title="Create a file in this challenge">
              <Icon name="plus" size={12} />
              <span class="file-name">New file</span>
            </button>
          {/if}
        {/if}
        {#if filesLoaded && !listError && files.length > 0}
          <ul>
            {#each files as f (f)}
              {@const [dir, name] = split(f)}
              <li>
                <button class="file" class:active={f === active} on:click={() => openFile(f)} title={f} aria-current={f === active ? 'true' : undefined}>
                  <span class="file-name mono"><span class="dir">{dir}</span>{name}</span>
                  {#if opening === f}
                    <span class="spinner tiny"></span>
                  {:else if dirtyPaths.has(f)}
                    <span class="dirty-dot" title="Unsaved changes"></span>
                  {/if}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </nav>
    {/if}

    <div class="edit">
      {#if activeBuf && activeBuf.conflict !== null}
        <div class="conflict-bar" role="alert">
          <Icon name="alert" size={14} />
          <span>This file changed on disk while you had unsaved edits here.</span>
          <button class="btn small" on:click={() => activeBuf && takeTheirs(activeBuf)}>Load disk version</button>
          <button class="btn small" on:click={() => activeBuf && keepMine(activeBuf)}>Keep mine</button>
        </div>
      {/if}
      <div class="cm-host" class:hidden={!active} bind:this={host}></div>
      {#if !active}
        <div class="center-state overlay">
          {#if listError}
            <span>Couldn’t load the workspace files.</span>
          {:else if !filesLoaded || opening}
            <span class="spinner"></span>
          {:else}
            <span>No files in this workspace.</span>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</section>

<style>
  .path {
    font-size: 12px;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
    padding-left: 4px;
  }
  .dir {
    color: var(--text-3);
  }
  .save-state {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11.5px;
    color: var(--text-3);
    white-space: nowrap;
  }
  .save-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
    opacity: 0.7;
    transition: background 0.2s var(--ease);
  }
  .save-state.dirty {
    color: var(--text-2);
  }
  .save-state.dirty .save-dot {
    background: var(--accent);
    opacity: 1;
  }
  .save-state.conflict {
    color: var(--warn);
  }
  .save-state.conflict .save-dot {
    background: var(--warn);
    opacity: 1;
  }
  .pos {
    min-width: 44px;
    text-align: right;
    font-size: 11px;
    color: var(--text-3);
    padding-right: 4px;
  }
  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .files {
    flex: none;
    width: 164px;
    overflow: auto;
    border-right: 1px solid var(--border);
    padding: 6px;
    background: color-mix(in srgb, var(--panel-2) 35%, var(--panel));
  }
  .files ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .files-msg {
    padding: 8px;
    font-size: 12px;
    color: var(--text-3);
  }
  .file {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 4px 8px;
    border: none;
    border-radius: var(--radius-s);
    background: none;
    text-align: left;
    cursor: pointer;
    color: var(--text-2);
    transition: background 0.12s var(--ease);
  }
  .file:hover {
    background: var(--panel-2);
    color: var(--text);
  }
  .file.active {
    background: var(--accent-soft);
    color: var(--text);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .file-name {
    flex: 1;
    min-width: 0;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .file.new {
    color: var(--text-3);
    margin-bottom: 2px;
  }
  .file.new .file-name {
    font-size: 12px;
  }
  .new-file {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 4px 2px 8px;
  }
  .new-file input {
    width: 100%;
    min-width: 0;
    height: 26px;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-s);
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    outline: none;
    transition: border-color 0.15s var(--ease);
  }
  .new-file input:focus {
    border-color: var(--accent);
  }
  .new-file input[aria-invalid='true'] {
    border-color: var(--err);
  }
  .new-file input::placeholder {
    color: var(--text-3);
  }
  .new-msg {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.4;
    color: var(--err);
    overflow-wrap: anywhere;
  }
  .new-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .dirty-dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }
  .spinner.tiny {
    width: 10px;
    height: 10px;
  }
  .edit {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--code-bg);
  }
  .cm-host {
    flex: 1;
    min-height: 0;
  }
  .cm-host.hidden {
    visibility: hidden;
  }
  .overlay {
    position: absolute;
    inset: 0;
  }
  .conflict-bar {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    font-size: 12.5px;
    background: var(--warn-soft);
    border-bottom: 1px solid color-mix(in srgb, var(--warn) 40%, transparent);
    color: var(--text);
  }
  .conflict-bar span {
    flex: 1 1 200px;
  }
  .conflict-bar :global(svg) {
    color: var(--warn);
  }
</style>
