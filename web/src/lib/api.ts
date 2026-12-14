import type {
  AppState,
  ChallengeDetail,
  CheckResult,
  TutorMessage,
  TutorRequest,
} from './types';

export class ApiError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
    this.name = 'ApiError';
  }
}

export interface EventHandlers {
  check(result: CheckResult): void;
  files(paths: string[]): void;
  progress(): void;
  /** Connection state. `reconnected` is true when this open follows a drop. */
  status(connected: boolean, reconnected: boolean): void;
}

export interface TutorStreamHandlers {
  delta(text: string): void;
  tool(name: string, detail: string): void;
  done(text: string): void;
  error(message: string): void;
}

/** Everything the UI needs from the engine. Implemented over HTTP, and by the mock. */
export interface Api {
  state(): Promise<AppState>;
  challenge(id: string): Promise<ChallengeDetail>;
  start(id: string): Promise<ChallengeDetail>;
  reset(id: string): Promise<ChallengeDetail>;
  check(id: string): Promise<void>;
  hint(id: string, stage: string): Promise<ChallengeDetail>;
  giveUp(id: string, stage: string): Promise<ChallengeDetail>;
  open(id: string): Promise<void>;
  heartbeat(id: string, seconds: number): Promise<void>;
  files(id: string): Promise<string[]>;
  readFile(id: string, path: string): Promise<{ path: string; content: string }>;
  writeFile(id: string, path: string, content: string, keepalive?: boolean): Promise<void>;
  /** Create a file that doesn't exist yet. Fails with a 409 rather than overwrite one. */
  createFile(id: string, path: string, content: string): Promise<void>;
  /** Subscribe to the challenge event stream. Returns an unsubscribe function. */
  events(id: string, handlers: EventHandlers): () => void;
  tutorHistory(id: string): Promise<TutorMessage[]>;
  /** Resolves when the reply stream has ended (after `done` or `error`). */
  tutorSend(id: string, req: TutorRequest, handlers: TutorStreamHandlers, signal?: AbortSignal): Promise<void>;
  tutorClear(id: string): Promise<void>;
}

let current: Api | null = null;

export function setApi(impl: Api): void {
  current = impl;
}

/** Late-bound proxy so components can import `api` before main.ts picks the implementation. */
export const api: Api = new Proxy({} as Api, {
  get(_target, prop: string) {
    if (!current) throw new Error('API not initialised');
    const value = (current as unknown as Record<string, unknown>)[prop];
    return typeof value === 'function' ? value.bind(current) : value;
  },
});

export function errorMessage(e: unknown): string {
  if (e instanceof Error) return e.message;
  return String(e);
}
