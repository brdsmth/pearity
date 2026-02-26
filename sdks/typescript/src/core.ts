import * as crypto from "crypto";
import * as fs from "fs";
import * as path from "path";
import * as zlib from "zlib";
import { execSync } from "child_process";

function detectGitBranch(): string {
  try {
    return execSync("git rev-parse --abbrev-ref HEAD", { stdio: ["pipe", "pipe", "pipe"] })
      .toString()
      .trim() || "main";
  } catch {
    return "main";
  }
}

const LARGE_BLOB_THRESHOLD = 4096;

export interface RunInputs {
  [key: string]: unknown;
}

export interface RunConfig {
  name: string;
  preset?: string;
  [key: string]: unknown;
}

export interface TimingData {
  wall_ms: number;
  prompt_tokens: number;
  completion_tokens: number;
  total_tokens: number;
  cost_estimate_usd?: number;
}

export interface RunData {
  id: string;
  created_at: string;
  inputs: RunInputs;
  config: RunConfig;
  steps: string[];
  provider_fingerprint: string;
  parameter_config: Record<string, unknown>;
  tool_schema_hash: string;
  capability_scope: string[];
  timing: TimingData;
  content_hashes: Record<string, string>;
  tags: string[];
  branch: string;
  status: string;
}

export interface StepRecord {
  id: string;
  name: string;
  step_type: string;
  started_at: string;
  ended_at: string;
  model_call?: ModelCallData;
  tool_call?: ToolCallData;
  computation?: ComputationData;
  children: string[];
  content_hash: string;
}

export interface ModelCallData {
  preset: string;
  request_hash: string;
  response_hash: string;
  provider: string;
  model_id: string;
  fingerprint: string;
  usage: { prompt_tokens: number; completion_tokens: number; total_tokens: number; cost_estimate_usd?: number };
}

export interface ToolCallData {
  tool_name: string;
  tool_schema_hash: string;
  request_hash: string;
  response_hash: string;
  duration_ms: number;
}

export interface ComputationData {
  description: string;
  input_hash: string;
  output_hash: string;
}

// ── Hashing helpers ────────────────────────────────────────────────────────

function contentHash(data: Buffer): string {
  return crypto.createHash("sha256").update(data).digest("hex");
}

function hashValue(value: unknown): string {
  const sorted = JSON.stringify(value, (_k, v: unknown) => {
    if (v !== null && typeof v === "object" && !Array.isArray(v)) {
      return Object.fromEntries(
        Object.entries(v as Record<string, unknown>).sort(([a], [b]) => a.localeCompare(b))
      );
    }
    return v;
  });
  return contentHash(Buffer.from(sorted, "utf8"));
}

function finalizeStepContent(
  step: Omit<StepRecord, "id" | "content_hash" | "ended_at">
): Pick<StepRecord, "id" | "content_hash" | "ended_at"> {
  const ended_at = new Date().toISOString();
  // Exclude timestamps from content hash — hash only logical content, not timing.
  const content = {
    name: step.name,
    step_type: step.step_type,
    model_call: step.model_call ?? null,
    tool_call: step.tool_call ?? null,
    computation: step.computation ?? null,
  };
  const hash = hashValue(content);
  return { id: hash, content_hash: hash, ended_at };
}

// ── RunContext ─────────────────────────────────────────────────────────────

export interface RunContextOptions {
  inputs?: RunInputs;
  config?: RunConfig;
  branch?: string;
  pearityDir?: string;
}

export class RunContext {
  private readonly inputs: RunInputs;
  private readonly config: RunConfig;
  public readonly branch: string;
  public readonly tags: string[] = [];
  private readonly createdAt: string;
  private readonly startedAt: number;
  private readonly steps: StepRecord[] = [];
  private promptTokens = 0;
  private completionTokens = 0;
  private readonly pearityDir: string;

  constructor(options: RunContextOptions = {}) {
    this.inputs = options.inputs ?? {};
    this.config = options.config ?? { name: "sdk-run" };
    this.branch = options.branch ?? detectGitBranch();
    this.createdAt = new Date().toISOString();
    this.startedAt = Date.now();
    this.pearityDir = options.pearityDir ?? path.join(process.cwd(), ".pearity");
  }

  recordModelCall(options: {
    preset: string;
    request: unknown;
    response: unknown;
    provider?: string;
    modelId?: string;
    fingerprint?: string;
    promptTokens?: number;
    completionTokens?: number;
    costUsd?: number;
  }): string {
    const reqBuf = Buffer.from(JSON.stringify(options.request), "utf8");
    const respBuf = Buffer.from(JSON.stringify(options.response), "utf8");
    const reqHash = contentHash(reqBuf);
    const respHash = contentHash(respBuf);

    if (reqBuf.length > LARGE_BLOB_THRESHOLD) this.storeBlob(reqHash, reqBuf);
    if (respBuf.length > LARGE_BLOB_THRESHOLD) this.storeBlob(respHash, respBuf);

    const pt = options.promptTokens ?? 0;
    const ct = options.completionTokens ?? 0;
    this.promptTokens += pt;
    this.completionTokens += ct;

    const base: Omit<StepRecord, "id" | "content_hash" | "ended_at"> = {
      name: `model_call:${options.preset}`,
      step_type: "model_call",
      started_at: new Date().toISOString(),
      children: [],
      model_call: {
        preset: options.preset,
        request_hash: reqHash,
        response_hash: respHash,
        provider: options.provider ?? "",
        model_id: options.modelId ?? "",
        fingerprint: options.fingerprint ?? `${options.provider ?? ""}:${options.modelId ?? ""}`,
        usage: { prompt_tokens: pt, completion_tokens: ct, total_tokens: pt + ct },
      },
    };
    const fin = finalizeStepContent(base);
    const step: StepRecord = { ...base, ...fin };
    this.steps.push(step);
    return step.id;
  }

  recordToolCall(options: {
    name: string;
    request: unknown;
    response: unknown;
    durationMs?: number;
  }): string {
    const reqBuf = Buffer.from(JSON.stringify(options.request), "utf8");
    const respBuf = Buffer.from(JSON.stringify(options.response), "utf8");
    const reqHash = contentHash(reqBuf);
    const respHash = contentHash(respBuf);

    if (reqBuf.length > LARGE_BLOB_THRESHOLD) this.storeBlob(reqHash, reqBuf);
    if (respBuf.length > LARGE_BLOB_THRESHOLD) this.storeBlob(respHash, respBuf);

    const base: Omit<StepRecord, "id" | "content_hash" | "ended_at"> = {
      name: `tool_call:${options.name}`,
      step_type: "tool_call",
      started_at: new Date().toISOString(),
      children: [],
      tool_call: {
        tool_name: options.name,
        tool_schema_hash: "",
        request_hash: reqHash,
        response_hash: respHash,
        duration_ms: options.durationMs ?? 0,
      },
    };
    const fin = finalizeStepContent(base);
    const step: StepRecord = { ...base, ...fin };
    this.steps.push(step);
    return step.id;
  }

  recordComputation(description: string, input?: unknown, output?: unknown): string {
    const base: Omit<StepRecord, "id" | "content_hash" | "ended_at"> = {
      name: description,
      step_type: "computation",
      started_at: new Date().toISOString(),
      children: [],
      computation: {
        description,
        input_hash: hashValue(input ?? null),
        output_hash: hashValue(output ?? null),
      },
    };
    const fin = finalizeStepContent(base);
    const step: StepRecord = { ...base, ...fin };
    this.steps.push(step);
    return step.id;
  }

  addTag(tag: string): void {
    this.tags.push(tag);
  }

  async finalize(): Promise<RunData> {
    const wallMs = Date.now() - this.startedAt;
    const allStepIds = this.steps.map((s) => s.id);
    const totalTokens = this.promptTokens + this.completionTokens;

    const runId = hashValue({ inputs: this.inputs, config: this.config, step_ids: allStepIds });

    const runData: RunData = {
      id: runId,
      created_at: this.createdAt,
      inputs: this.inputs,
      config: this.config,
      steps: allStepIds,
      provider_fingerprint: "",
      parameter_config: {},
      tool_schema_hash: "",
      capability_scope: [],
      timing: {
        wall_ms: wallMs,
        prompt_tokens: this.promptTokens,
        completion_tokens: this.completionTokens,
        total_tokens: totalTokens,
      },
      content_hashes: Object.fromEntries(this.steps.map((s) => [s.id, s.content_hash])),
      tags: [...this.tags],
      branch: this.branch,
      status: "complete",
    };

    if (!fs.existsSync(this.pearityDir)) {
      console.warn(`[pearity] Warning: .pearity not found at ${this.pearityDir}. Run not persisted.`);
      return runData;
    }

    const runsDir = path.join(this.pearityDir, "runs");
    fs.mkdirSync(runsDir, { recursive: true });
    fs.writeFileSync(path.join(runsDir, `${runId}.json`), JSON.stringify(runData, null, 2));

    for (const step of this.steps) {
      fs.writeFileSync(path.join(runsDir, `${step.id}.step.json`), JSON.stringify(step, null, 2));
    }

    const indexDir = path.join(this.pearityDir, "index");
    fs.mkdirSync(indexDir, { recursive: true });
    const indexEntry = JSON.stringify({
      id: runId, created_at: this.createdAt, branch: this.branch, tags: this.tags,
      status: "complete", step_count: this.steps.length, total_tokens: totalTokens,
    });
    fs.appendFileSync(path.join(indexDir, "runs.idx"), indexEntry + "\n");

    const refsDir = path.join(this.pearityDir, "refs", "heads");
    fs.mkdirSync(refsDir, { recursive: true });
    fs.writeFileSync(path.join(refsDir, this.branch), runId);

    console.log(`[pearity] Run captured: ${runId.slice(0, 12)}... (${this.steps.length} steps, ${totalTokens} tokens)`);
    return runData;
  }

  private storeBlob(hash: string, data: Buffer): void {
    const dir = path.join(this.pearityDir, "objects", hash.slice(0, 2));
    fs.mkdirSync(dir, { recursive: true });
    const blobPath = path.join(dir, `${hash}.gz`);
    if (!fs.existsSync(blobPath)) {
      fs.writeFileSync(blobPath, zlib.gzipSync(data));
    }
  }
}

export async function startRun(options: RunContextOptions = {}): Promise<RunContext> {
  return new RunContext(options);
}
