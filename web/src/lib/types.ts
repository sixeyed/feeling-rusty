// Mirrors docs/api.md. Keep the two in step.

export type Status = 'new' | 'started' | 'passed' | 'mastered';
export type Kind = 'write' | 'fix-compile' | 'fix-bug' | 'refactor' | 'extend' | 'issue' | 'capstone';

export interface ChallengeSummary {
  id: string;
  title: string;
  level: number;
  kind: Kind;
  summary: string;
  estimate_minutes: number;
  topics: string[];
  status: Status;
  stages_total: number;
  stages_done: number;
}

export interface Level {
  level: number;
  title: string;
  description: string;
  /** False for levels whose content isn't finished: shown greyed out, not openable. */
  available: boolean;
  challenges: ChallengeSummary[];
}

export interface AppState {
  levels: Level[];
  suggested: string | null;
  tutor: { available: boolean; reason: string | null };
  cargo: { available: boolean; version: string | null };
  workspace_root: string;
  version: string;
}

export type StageState = 'locked' | 'active' | 'passed' | 'revealed';

export interface Stage {
  id: string;
  title: string;
  state: StageState;
  brief: string | null;
  hints_total: number;
  hints: string[];
  walkthrough: string | null;
}

export interface SolutionFile {
  path: string;
  content: string;
}

export interface LibraryLink {
  title: string;
  url: string;
}

/** Further reading for one of the challenge's topics. */
export interface LibraryTopic {
  id: string;
  title: string;
  links: LibraryLink[];
}

export interface ChallengeDetail extends ChallengeSummary {
  prerequisites: string[];
  library: LibraryTopic[];
  /** False when the server has no `code` command, e.g. in a container. */
  can_open_editor: boolean;
  intro: string;
  started: boolean;
  workspace: string | null;
  stages: Stage[];
  solution: SolutionFile[] | null;
  check: CheckResult | null;
  elapsed_seconds: number;
}

export type CheckStatus = 'running' | 'passed' | 'failed' | 'build-error';
export type ItemStatus = 'passed' | 'failed' | 'build-error';
/** 'skipped': a miri check where the pinned nightly or its Miri isn't installed, or Miri couldn't build its standard library. It neither passes nor fails the stage. */
export type CheckItemStatus = ItemStatus | 'skipped';

export interface TestResult {
  name: string;
  status: 'passed' | 'failed' | 'ignored' | 'not-run';
  output: string | null;
}

export interface CheckItem {
  kind: 'test' | 'clippy' | 'fmt' | 'doctest' | 'unit' | 'regression' | 'answer' | 'source' | 'miri' | 'deny';
  title: string;
  status: CheckItemStatus;
  tests: TestResult[];
  output: string;
}

export interface CheckStage {
  stage: string;
  status: ItemStatus;
  items: CheckItem[];
}

export interface CheckResult {
  seq: number;
  status: CheckStatus;
  started_at: string;
  duration_ms: number | null;
  stages: CheckStage[];
}

export type TutorKind = 'chat' | 'explain' | 'review';

export interface TutorMessage {
  role: 'user' | 'assistant';
  kind: TutorKind;
  text: string;
}

export interface TutorRequest {
  message: string;
  kind: TutorKind;
  attachment: string | null;
}
