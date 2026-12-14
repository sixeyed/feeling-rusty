import { ApiError, type Api, type EventHandlers, type TutorStreamHandlers } from './api';
import { createSseParser } from './sse';
import type { AppState, ChallengeDetail, CheckResult, TutorMessage, TutorRequest } from './types';

const BASE = '/api';

function challengeUrl(id: string, rest = ''): string {
  return `${BASE}/challenges/${encodeURIComponent(id)}${rest}`;
}

async function failure(res: Response): Promise<ApiError> {
  let message = `${res.status} ${res.statusText}`.trim();
  try {
    const text = (await res.text()).trim();
    try {
      const body = JSON.parse(text);
      if (body && typeof body.error === 'string') message = body.error;
    } catch {
      // A short plain-text reason, e.g. the engine refusing a Host it doesn't answer to.
      if (text && text.length <= 300 && !text.startsWith('<')) message = text;
    }
  } catch {
    /* no body: keep the status line */
  }
  return new ApiError(res.status, message);
}

async function request(method: string, url: string, body?: unknown, extra?: RequestInit): Promise<Response> {
  let res: Response;
  try {
    res = await fetch(url, {
      method,
      headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
      ...extra,
    });
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') throw e;
    throw new ApiError(0, 'Can’t reach the app. Is `rusty` still running?');
  }
  if (!res.ok) throw await failure(res);
  return res;
}

async function json<T>(method: string, url: string, body?: unknown): Promise<T> {
  const res = await request(method, url, body);
  return (await res.json()) as T;
}

async function empty(method: string, url: string, body?: unknown, extra?: RequestInit): Promise<void> {
  await request(method, url, body, extra);
}

function parse<T>(raw: string): T | null {
  try {
    return JSON.parse(raw) as T;
  } catch {
    return null;
  }
}

export const httpApi: Api = {
  state: () => json<AppState>('GET', `${BASE}/state`),
  challenge: (id) => json<ChallengeDetail>('GET', challengeUrl(id)),
  start: (id) => json<ChallengeDetail>('POST', challengeUrl(id, '/start')),
  reset: (id) => json<ChallengeDetail>('POST', challengeUrl(id, '/reset')),
  check: (id) => empty('POST', challengeUrl(id, '/check')),
  hint: (id, stage) => json<ChallengeDetail>('POST', challengeUrl(id, '/hint'), { stage }),
  giveUp: (id, stage) => json<ChallengeDetail>('POST', challengeUrl(id, '/give-up'), { stage }),
  open: (id) => empty('POST', challengeUrl(id, '/open')),
  heartbeat: (id, seconds) => empty('POST', challengeUrl(id, '/heartbeat'), { seconds }),
  files: async (id) => (await json<{ files: string[] }>('GET', challengeUrl(id, '/files'))).files,
  readFile: (id, path) =>
    json<{ path: string; content: string }>('GET', challengeUrl(id, `/file?path=${encodeURIComponent(path)}`)),
  writeFile: (id, path, content, keepalive) =>
    empty('PUT', challengeUrl(id, `/file?path=${encodeURIComponent(path)}`), { content }, keepalive ? { keepalive: true } : undefined),
  createFile: (id, path, content) => empty('POST', challengeUrl(id, `/file?path=${encodeURIComponent(path)}`), { content }),

  events(id: string, handlers: EventHandlers): () => void {
    let source: EventSource | null = null;
    let closed = false;
    let dropped = false;
    let attempt = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;

    const connect = () => {
      if (closed) return;
      source = new EventSource(challengeUrl(id, '/events'));
      source.onopen = () => {
        attempt = 0;
        handlers.status(true, dropped);
        dropped = false;
      };
      source.addEventListener('check', (e) => {
        const data = parse<CheckResult>((e as MessageEvent).data);
        if (data) handlers.check(data);
      });
      source.addEventListener('files', (e) => {
        const data = parse<{ paths?: string[] }>((e as MessageEvent).data);
        handlers.files(data?.paths ?? []);
      });
      source.addEventListener('progress', () => handlers.progress());
      source.onerror = () => {
        if (closed) return;
        dropped = true;
        handlers.status(false, false);
        // The browser retries on its own while CONNECTING. Once CLOSED (e.g. the
        // engine answered with an error status) we have to reconnect ourselves.
        if (source && source.readyState === EventSource.CLOSED) {
          source.close();
          attempt += 1;
          const delay = Math.min(1000 * 2 ** Math.min(attempt, 4), 10000);
          timer = setTimeout(connect, delay);
        }
      };
    };
    connect();

    return () => {
      closed = true;
      if (timer) clearTimeout(timer);
      source?.close();
    };
  },

  tutorHistory: async (id) => (await json<{ messages: TutorMessage[] }>('GET', challengeUrl(id, '/tutor'))).messages,

  async tutorSend(id: string, req: TutorRequest, handlers: TutorStreamHandlers, signal?: AbortSignal): Promise<void> {
    const res = await request('POST', challengeUrl(id, '/tutor'), req, {
      signal,
      headers: { 'Content-Type': 'application/json', Accept: 'text/event-stream' },
    });
    if (!res.body) throw new ApiError(0, 'The tutor returned an empty response.');

    let finished = false;
    const parser = createSseParser(({ event, data }) => {
      if (finished) return;
      const payload = parse<Record<string, string>>(data) ?? {};
      switch (event) {
        case 'delta':
          handlers.delta(payload.text ?? '');
          break;
        case 'tool':
          handlers.tool(payload.name ?? '', payload.detail ?? '');
          break;
        case 'done':
          finished = true;
          handlers.done(payload.text ?? '');
          break;
        case 'error':
          finished = true;
          handlers.error(payload.message ?? 'The tutor failed.');
          break;
      }
    });

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    try {
      for (;;) {
        const { value, done } = await reader.read();
        if (done) break;
        parser.feed(decoder.decode(value, { stream: true }));
        if (finished) break;
      }
      parser.feed(decoder.decode());
      parser.flush();
    } finally {
      reader.cancel().catch(() => {});
    }
    if (!finished) handlers.error('The tutor stopped before finishing its reply.');
  },

  tutorClear: (id) => empty('DELETE', challengeUrl(id, '/tutor')),
};
