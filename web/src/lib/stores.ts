import { readable, writable } from 'svelte/store';

// ---- local storage (never throws) -----------------------------------------

export function loadSetting<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(`rw.${key}`);
    if (raw === null) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

export function saveSetting(key: string, value: unknown): void {
  try {
    localStorage.setItem(`rw.${key}`, JSON.stringify(value));
  } catch {
    /* private mode or quota: settings just don't persist */
  }
}

// ---- routing ----------------------------------------------------------------

export type Route = { name: 'home' } | { name: 'challenge'; id: string } | { name: 'not-found' };

function parseRoute(hash: string): Route {
  const path = hash.replace(/^#/, '') || '/';
  if (path === '/' || path === '') return { name: 'home' };
  const m = /^\/c\/([^/?]+)\/?$/.exec(path);
  if (m) return { name: 'challenge', id: decodeURIComponent(m[1]) };
  return { name: 'not-found' };
}

export const route = readable<Route>(parseRoute(location.hash), (set) => {
  const update = () => set(parseRoute(location.hash));
  window.addEventListener('hashchange', update);
  return () => window.removeEventListener('hashchange', update);
});

export function challengeHref(id: string): string {
  return `#/c/${encodeURIComponent(id)}`;
}

// ---- theme ------------------------------------------------------------------

export type Theme = 'dark' | 'light';

function initialTheme(): Theme {
  try {
    const t = localStorage.getItem('rw.theme');
    if (t === 'light' || t === 'dark') return t;
  } catch {
    /* ignore */
  }
  return 'dark';
}

export const theme = writable<Theme>(initialTheme());

theme.subscribe((t) => {
  document.documentElement.dataset.theme = t;
  try {
    localStorage.setItem('rw.theme', t);
  } catch {
    /* ignore */
  }
});

export function toggleTheme(): void {
  theme.update((t) => (t === 'dark' ? 'light' : 'dark'));
}

// ---- toasts -----------------------------------------------------------------

export type ToastKind = 'error' | 'info' | 'success';
export interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
}

export const toasts = writable<Toast[]>([]);
let nextToast = 1;

export function dismissToast(id: number): void {
  toasts.update((list) => list.filter((t) => t.id !== id));
}

export function toast(message: string, kind: ToastKind = 'info', ms?: number): void {
  const id = nextToast++;
  toasts.update((list) => {
    // Don't stack identical messages (e.g. a failing poll).
    const rest = list.filter((t) => !(t.kind === kind && t.message === message));
    return [...rest.slice(-3), { id, kind, message }];
  });
  setTimeout(() => dismissToast(id), ms ?? (kind === 'error' ? 7000 : 3500));
}

export function toastError(e: unknown, prefix?: string): void {
  if (e instanceof DOMException && e.name === 'AbortError') return;
  const msg = e instanceof Error ? e.message : String(e);
  toast(prefix ? `${prefix}: ${msg}` : msg, 'error');
}
