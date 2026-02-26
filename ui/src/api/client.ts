const BASE = '/api';

async function apiFetch<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE}${path}`, options);
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: { message: res.statusText } }));
    throw new Error(err?.error?.message ?? res.statusText);
  }
  return res.json();
}

// Types
export interface RunEntry {
  id: { '0': string } | string;  // ContentHash wraps a String
  created_at: string;
  branch: string | null;
  tags: string[];
  status: string;
  step_count: number;
  total_tokens: number;
  cost_estimate_usd: number | null;
}

export interface Run {
  id: string | { '0': string };
  parent_id?: string | null;
  created_at: string;
  inputs: Record<string, unknown>;
  config: { name: string; preset?: string };
  steps: string[];
  timing?: { wall_ms: number; prompt_tokens: number; completion_tokens: number; total_tokens: number; cost_estimate_usd?: number };
  tags: string[];
  branch?: string | null;
  status: string;
}

export interface Step {
  id: string;
  name: string;
  step_type: string;
  started_at: string;
  ended_at: string;
  model_call?: { preset: string; provider: string; model_id: string; usage: { prompt_tokens: number; completion_tokens: number; total_tokens: number } };
  tool_call?: { tool_name: string; duration_ms: number };
  computation?: { description: string };
  children: string[];
}

export interface DiffSummary {
  steps_added: number;
  steps_removed: number;
  steps_modified: number;
  steps_unchanged: number;
  total_token_delta: number;
  description: string;
}

export interface RunDiff {
  run_a: string;
  run_b: string;
  input_diff: { changed: boolean; ops: unknown[] };
  config_diff: { changed: boolean; ops: unknown[] };
  step_diffs: unknown[];
  summary: DiffSummary;
}

export interface Stats {
  total_runs: number;
  runs_today: number;
  total_branches: number;
  total_tokens: number;
  total_cost_usd: number;
}

export interface Paginated<T> {
  data: T[];
  meta: { total: number; offset: number; limit: number };
}

export interface Single<T> {
  data: T;
}

export interface BranchInfo {
  name: string;
  run_id: string | null;
}

export interface EvalResult {
  name: string;
  passed: boolean;
  details: string;
  metrics: Record<string, number>;
}

export interface EvalReport {
  suite_name: string;
  target_run_id: string;
  results: EvalResult[];
  passed: boolean;
  total: number;
  passed_count: number;
  failed_count: number;
}

// Helper: extract string from ContentHash which may be { '0': string } or a plain string
export function hashStr(id: unknown): string {
  if (typeof id === 'string') return id;
  if (id && typeof id === 'object' && '0' in (id as object)) return (id as Record<string, string>)['0'];
  return String(id);
}

export const api = {
  listRuns: (params?: { branch?: string; tag?: string; limit?: number; offset?: number }) => {
    const p = new URLSearchParams();
    if (params?.branch) p.set('branch', params.branch);
    if (params?.tag) p.set('tag', params.tag);
    if (params?.limit != null) p.set('limit', String(params.limit));
    if (params?.offset != null) p.set('offset', String(params.offset));
    return apiFetch<Paginated<RunEntry>>(`/runs?${p}`);
  },

  getRun: (id: string) => apiFetch<Single<Run>>(`/runs/${id}`),
  getSteps: (runId: string) => apiFetch<Single<Step[]>>(`/runs/${runId}/steps`),
  getStep: (runId: string, stepId: string) => apiFetch<Single<Step>>(`/runs/${runId}/steps/${stepId}`),
  getDiff: (a: string, b: string) => apiFetch<Single<RunDiff>>(`/diff?a=${a}&b=${b}`),
  listBranches: () => apiFetch<Single<BranchInfo[]>>('/branches'),
  listTags: () => apiFetch<Single<BranchInfo[]>>('/tags'),
  listPromotions: () => apiFetch<Single<BranchInfo[]>>('/promotions'),
  getEvals: (runId: string) => apiFetch<Single<EvalReport>>(`/evals/${runId}`),
  getStats: () => apiFetch<Single<Stats>>('/stats'),
  promote: (runId: string, stage: string) =>
    apiFetch<Single<unknown>>('/promote', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ run_id: runId, stage }),
    }),
  replay: (runId: string, mode: string) =>
    apiFetch<Single<{ new_run_id: string }>>('/replay', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ run_id: runId, mode }),
    }),
};
