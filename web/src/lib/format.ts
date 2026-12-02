import type { Kind, StageState, Status } from './types';

export const KIND_LABEL: Record<Kind, string> = {
  write: 'Write',
  'fix-compile': 'Fix the build',
  'fix-bug': 'Fix a bug',
  refactor: 'Refactor',
  extend: 'Extend',
  issue: 'Issue',
  capstone: 'Capstone',
};

export const STATUS_LABEL: Record<Status, string> = {
  new: 'New',
  started: 'Started',
  passed: 'Passed',
  mastered: 'Mastered',
};

export const STAGE_STATE_LABEL: Record<StageState, string> = {
  locked: 'Locked',
  active: 'In progress',
  passed: 'Passed',
  revealed: 'Solution shown',
};

export function shortStageLabel(id: string, index: number): string {
  if (id === 'core') return 'Core';
  const m = /^stretch(\d+)$/.exec(id);
  if (m) return `Stretch ${m[1]}`;
  return `Stage ${index + 1}`;
}

export function formatElapsed(totalSeconds: number): string {
  const s = Math.max(0, Math.floor(totalSeconds));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  return h > 0 ? `${h}:${pad(m)}:${pad(sec)}` : `${m}:${pad(sec)}`;
}

export function formatDuration(ms: number | null): string {
  if (ms === null) return '';
  if (ms < 1000) return `${ms} ms`;
  if (ms < 60000) return `${(ms / 1000).toFixed(1)} s`;
  return `${Math.floor(ms / 60000)}m ${Math.round((ms % 60000) / 1000)}s`;
}

export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand('copy');
      ta.remove();
      return ok;
    } catch {
      return false;
    }
  }
}
