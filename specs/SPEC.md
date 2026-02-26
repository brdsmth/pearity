# Pearity — Consolidated Specification

**Consolidated:** 2026-02-26
**Source documents:** `pearity-implementation-spec.md`, `pearity-web-ui-spec.md`, `pearity-documentation-spec.md`
**Version:** 0.1.0

This document consolidates the three original specification files into a single reference. Parts I–III map 1:1 to the original documents.

**Implementation status (as of consolidation date):**

| Part | Status |
|------|--------|
| I — Core Implementation (M1–M9) | ✅ Implemented |
| II — Web UI (M-UI-1 through M-UI-3) | ✅ Implemented |
| III — Documentation (M-DOCS-1 through M-DOCS-3) | ✅ M-DOCS-1 and M-DOCS-2 complete; M-DOCS-3 (LLM validation) pending |

**Known deferred items:**
- Pearity Language layer (optional, future)
- Remote storage backends (S3/GCS — `Store` trait is designed for it)
- Multi-user / collaboration
- Real-time streaming capture

---

# Part I — Core Implementation

*Original: `pearity-implementation-spec.md`*

---

## 1. Project Overview

Pearity is a version control system for stochastic computation. It captures every AI system execution as an immutable, content-addressed **Run** that can be replayed, diffed, evaluated, promoted, and branched.

**Analogy:** Git is to source code as Pearity is to AI execution traces.

**Primary output of execution is not a value — it is a versionable artifact.**

---

## 2. System Architecture

Pearity has two layers:

```
┌─────────────────────────────────────────────────┐
│           Pearity Language (Optional)           │
│   run, step, tool, model, policy, result,       │
│   replay, diff, eval, promote                   │
├─────────────────────────────────────────────────┤
│           Pearity Core (Artifact Engine)        │
│   Run Store │ Trace Hashing │ Diff Engine │      │
│   Eval Framework │ Promotion │ Capabilities     │
├─────────────────────────────────────────────────┤
│           Provider Layer                        │
│   OpenAI │ Anthropic │ Bedrock │ HTTP │ Local   │
├─────────────────────────────────────────────────┤
│           Storage Layer                         │
│   Content-Addressed Store │ Dedup │ Compression │
└─────────────────────────────────────────────────┘
```

**Implement bottom-up: Storage → Core → Provider Layer → CLI → Language (last).**

---

## 3. Implementation Phases

- Phase 1: Storage Layer + Run Data Model
- Phase 2: Pearity Core (Artifact Engine)
- Phase 3: Provider Abstraction + Model Rectification
- Phase 4: CLI + SDK Instrumentation
- Phase 5: Pearity Language (Optional, Future)

---

## 4. Phase 1: Storage Layer + Run Data Model

### 4.1 Run Schema

A **Run** is the atomic unit. Every Run is immutable and content-addressed.

```typescript
interface Run {
  // Identity
  id: RunId;                        // Content hash of the run (SHA-256)
  parent_id?: RunId;                // If branched from another run
  created_at: ISO8601Timestamp;

  // Inputs
  inputs: ResolvedInputs;           // Fully resolved input snapshot
  config: RunConfig;                // Parameters, model presets, etc.

  // Execution Tree
  steps: Step[];                    // Ordered step tree (see below)

  // Metadata
  provider_fingerprint: string;     // Provider + model version fingerprint
  parameter_config: ModelParams;    // temperature, top_p, max_tokens, etc.
  tool_schema_hash: string;         // Hash of tool definitions exposed
  capability_scope: string[];       // Capabilities granted to this run
  timing: TimingMetadata;           // Wall clock, token counts, latencies
  content_hashes: ContentHashes;    // Per-step content hashes

  // Lineage
  tags: string[];                   // User-defined tags
  branch?: string;                  // Branch name (like git branches)
  promoted_to?: string;             // Promotion label (e.g., "production")
}
```

### 4.2 Step Schema

Steps are the nodes of the execution tree within a Run.

```typescript
interface Step {
  id: StepId;                       // Content hash
  parent_step_id?: StepId;          // For nested steps
  type: "model_call" | "tool_call" | "computation" | "branch" | "eval";
  name: string;                     // Human-readable label
  started_at: ISO8601Timestamp;
  ended_at: ISO8601Timestamp;

  // For model calls
  model_call?: {
    preset: string;                 // References a model preset name
    request: ModelRequest;          // Canonical request (see §6)
    response: ModelResponse;        // Canonical response
    provider: string;               // Resolved provider name
    model_id: string;               // Resolved model identifier
    fingerprint: string;            // Model version fingerprint
    usage: TokenUsage;              // prompt_tokens, completion_tokens, etc.
  };

  // For tool calls
  tool_call?: {
    tool_name: string;
    tool_schema_hash: string;
    request: unknown;               // Serialized tool input
    response: unknown;              // Serialized tool output
    duration_ms: number;
  };

  // For computation steps
  computation?: {
    description: string;
    input_hash: string;
    output_hash: string;
  };

  children: StepId[];               // Child steps (for nesting)
  content_hash: string;             // Hash of this step's content
}
```

### 4.3 Content-Addressed Storage

All objects are stored content-addressed using SHA-256.

```
Storage Layout:
  .pearity/
    config.toml                     # Project config, model presets
    objects/
      <sha256-prefix>/<sha256>      # Content-addressed blobs (gzip compressed)
    runs/
      <run-id>.json                 # Run manifests (point into objects/)
    refs/
      branches/
        main                        # Points to latest run on branch
        experiment/prompt-v2        # Experiment branches
      tags/
        v1.0                        # Tagged runs
      promotions/
        production                  # Currently promoted run
        staging
    index/
      runs.idx                      # Run index (timestamp, tags, branch)
      steps.idx                     # Step index for search
```

**Storage requirements:**

- All blobs gzip-compressed before write.
- Deduplication: identical content across runs shares the same object.
- Large payloads (model responses) stored as separate blobs, referenced by hash.
- Run manifests are lightweight JSON pointing to blob hashes.

**Implementation notes:**

- Start with local filesystem storage. Abstract behind a `Store` trait/interface for future remote backends (S3, GCS, etc.).
- Use the first 2 characters of the hash as a directory prefix (like git) to avoid filesystem limits.

```typescript
interface Store {
  put(content: Uint8Array): Promise<Hash>;
  get(hash: Hash): Promise<Uint8Array | null>;
  has(hash: Hash): Promise<boolean>;
  list(prefix?: string): AsyncIterable<Hash>;
}

interface RefStore {
  setRef(path: string, runId: RunId): Promise<void>;
  getRef(path: string): Promise<RunId | null>;
  listRefs(prefix: string): Promise<string[]>;
  deleteRef(path: string): Promise<void>;
}
```

---

## 5. Phase 2: Pearity Core (Artifact Engine)

### 5.1 Run Capture

```typescript
interface RunContext {
  startRun(inputs: ResolvedInputs, config: RunConfig): RunBuilder;
}

interface RunBuilder {
  recordModelCall(preset: string, request: ModelRequest, response: ModelResponse): StepId;
  recordToolCall(name: string, request: unknown, response: unknown): StepId;
  recordComputation(description: string, input: unknown, output: unknown): StepId;
  enterStep(name: string): void;
  exitStep(): void;
  finalize(): Promise<Run>;
}
```

### 5.2 Structured Diff Engine

```typescript
interface RunDiff {
  run_a: RunId;
  run_b: RunId;
  input_diff: InputDiff;
  config_diff: ConfigDiff;
  step_diffs: StepDiff[];
  summary: DiffSummary;
}

interface StepDiff {
  step_a?: StepId;
  step_b?: StepId;
  type: "added" | "removed" | "modified" | "unchanged";
  model_diff?: {
    request_diff: TextDiff;
    response_diff: TextDiff;
    config_changed: boolean;
    model_changed: boolean;
  };
  tool_diff?: {
    request_diff: unknown;
    response_diff: unknown;
    schema_changed: boolean;
  };
}
```

**Diff implementation priorities:**

1. Text diff (line-level and word-level) for model request/response content.
2. Structural diff for JSON payloads (tool calls, configs).
3. Tree diff for step trees (handle added/removed/reordered steps).
4. Summary generation: "3 steps changed, model upgraded from gpt-4 to gpt-4-turbo, prompt modified in step 2."

### 5.3 Replay Engine

Three replay modes:

```typescript
enum ReplayMode {
  LIVE = "live",
  FROZEN = "frozen",
  HYBRID = "hybrid"
}

interface ReplayConfig {
  mode: ReplayMode;
  source_run: RunId;
  re_execute_steps?: StepId[];
  config_overrides?: Partial<RunConfig>;
  input_overrides?: Partial<ResolvedInputs>;
}
```

**Key behavior:**

- FROZEN replay must produce a new Run with identical content hashes for all steps.
- LIVE replay produces a new Run; content hashes will likely differ (nondeterminism).
- HYBRID replay re-executes specified steps, replays the rest from stored outputs.
- All replays record their `parent_id` pointing to the source run.

### 5.4 Evaluation Framework

```typescript
interface EvalDefinition {
  name: string;
  description: string;
  type: "assertion" | "comparison" | "scoring";
  assertion?: (run: Run) => EvalResult;
  comparison?: (baseline: Run, candidate: Run) => EvalResult;
  scoring?: (run: Run) => EvalScore;
}

interface EvalResult {
  passed: boolean;
  details: string;
  metrics?: Record<string, number>;
}

interface EvalScore {
  score: number;           // 0.0 - 1.0
  breakdown: Record<string, number>;
  details: string;
}
```

### 5.5 Promotion and Branching

```typescript
interface PromotionGate {
  promote(runId: RunId, stage: string): Promise<void>;
  getPromoted(stage: string): Promise<RunId | null>;
  getPromotionHistory(stage: string): Promise<PromotionRecord[]>;
}

interface BranchManager {
  createBranch(name: string, fromRun: RunId): Promise<void>;
  getBranch(name: string): Promise<RunId | null>;
  listBranches(): Promise<string[]>;
  updateBranch(name: string, runId: RunId): Promise<void>;
  deleteBranch(name: string): Promise<void>;
}
```

### 5.6 Capability Enforcement Layer

```typescript
interface CapabilityPolicy {
  name: string;
  allowed_providers?: string[];
  allowed_models?: string[];
  max_tokens_per_run?: number;
  max_cost_per_run?: number;
  max_steps_per_run?: number;
  allowed_tools?: string[];
  denied_tools?: string[];
  redaction_rules?: RedactionRule[];
}

interface RedactionRule {
  pattern: RegExp;
  replacement: string;
  applies_to: ("inputs" | "model_request" | "model_response" | "tool_request" | "tool_response")[];
}
```

---

## 6. Phase 3: Provider Abstraction + Model Rectification

### 6.1 Model Resolution Pipeline

```
User code calls model preset name
        ↓
  Preset Resolution (config lookup)
        ↓
  Provider Adapter (normalize to canonical format)
        ↓
  Transport (HTTP/SDK/local process)
        ↓
  Response Normalization (canonical response + fingerprint)
```

### 6.2 Canonical Request/Response

```typescript
interface ModelRequest {
  messages: Message[];
  model: string;
  parameters: ModelParams;
  tools?: ToolDefinition[];
  system?: string;
  metadata?: Record<string, unknown>;
}

interface ModelResponse {
  content: string | ContentBlock[];
  tool_calls?: ToolCall[];
  finish_reason: "stop" | "tool_use" | "length" | "error";
  usage: TokenUsage;
  model: string;
  fingerprint: string;
  raw_response?: unknown;
}

interface TokenUsage {
  prompt_tokens: number;
  completion_tokens: number;
  total_tokens: number;
  cost_estimate_usd?: number;
}
```

### 6.3 Provider Interface

```typescript
interface ModelProvider {
  name: string;
  complete(request: ModelRequest): Promise<ModelResponse>;
  stream?(request: ModelRequest): AsyncIterable<ModelResponseChunk>;
  listModels(): Promise<string[]>;
  getFingerprint(model: string): Promise<string>;
}
```

### 6.4 Model Presets (Configuration)

```toml
# .pearity/config.toml

[presets.fast]
provider = "openai"
model = "gpt-4o-mini"
temperature = 0.0
max_tokens = 1000

[presets.strong]
provider = "anthropic"
model = "claude-sonnet-4-20250514"
temperature = 0.0
max_tokens = 4096

[presets.local]
provider = "http"
endpoint = "http://localhost:8000/v1/chat/completions"
model = "llama-3-8b"
temperature = 0.7

[presets.cheap]
provider = "bedrock"
model = "anthropic.claude-3-haiku-20240307-v1:0"
temperature = 0.0
budget_max_usd = 0.10
```

**User code only ever references preset names, never vendor details.**

### 6.5 Built-in Providers

| Priority | Provider | Transport | Notes |
|----------|----------|-----------|-------|
| P0 | OpenAI | HTTP (openai SDK) | Chat completions API |
| P0 | Anthropic | HTTP (anthropic SDK) | Messages API |
| P1 | HTTP (generic) | HTTP | Any OpenAI-compatible endpoint |
| P1 | Local | subprocess | vLLM, TGI, Ollama |
| P2 | Bedrock | AWS SDK | Cross-region, IAM auth |

---

## 7. Phase 4: CLI + SDK Instrumentation

### 7.1 CLI Commands

```bash
pearity init
pearity run -- python my_agent.py --input "hello"
pearity log
pearity log --branch main
pearity log --tag v1.0
pearity log --last 10
pearity show <run-id>
pearity show <run-id> --steps
pearity show <run-id> --step <step-id>
pearity diff <run-a> <run-b>
pearity diff <run-a> <run-b> --summary
pearity replay <run-id>
pearity replay <run-id> --frozen
pearity replay <run-id> --hybrid --re-execute step-3,step-5
pearity eval <run-id> --suite my_evals
pearity eval <run-id> --baseline <baseline-run-id>
pearity branch create experiment/new-prompt <run-id>
pearity branch list
pearity promote <run-id> staging
pearity promote <run-id> production
pearity tag <run-id> v1.0
pearity export <run-id> --format json
pearity export <run-id> --format markdown
pearity ui
pearity ui --port 8080
pearity ui --no-open
```

### 7.2 SDK Instrumentation (Python)

```python
import pearity

# Option A: Decorator
@pearity.trace
def my_agent(query: str) -> str:
    ...

# Option B: Context manager
with pearity.run_context(inputs={"query": "hello"}) as run:
    run.record_model_call(
        preset="fast",
        request={...},
        response={...},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=120,
        completion_tokens=80,
        cost_usd=0.00003,
    )

# Option C: Auto-instrumentation (zero code changes)
pearity.instrument()  # patches openai and anthropic clients
```

### 7.3 SDK Instrumentation (TypeScript)

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "hello" },
  config: { name: "my-agent" },
});

ctx.recordModelCall({
  preset: "fast",
  request: { messages: [...] },
  response: { choices: [...] },
  provider: "openai",
  modelId: "gpt-4o-mini",
  promptTokens: 120,
  completionTokens: 80,
  costUsd: 0.00003,
});

await ctx.finalize();
```

---

## 8. Configuration

```toml
# .pearity/config.toml

[project]
name = "my-ai-app"
version = "0.1.0"

[storage]
backend = "local"
path = ".pearity"
compression = "gzip"
dedup = true

[defaults]
branch = "main"
replay_mode = "frozen"

[privacy]
[[privacy.redactions]]
pattern = "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b"
replacement = "[REDACTED_EMAIL]"
applies_to = ["inputs", "model_request", "model_response"]

[capabilities.default]
max_tokens_per_run = 100000
max_cost_per_run = 5.00
max_steps_per_run = 50
allowed_tools = ["search", "calculator"]
```

---

## 9. Technology Stack

| Component | Choice | Rationale |
|-----------|--------|-----------|
| Primary language | Rust | Performance for hashing, diffing, storage |
| SDK bindings | Python + TypeScript | Dominant AI dev ecosystems |
| Storage (local) | Filesystem (content-addressed) | Simple, no dependencies, git-like |
| Storage (remote) | S3-compatible (future) | Standard, cheap, widely available |
| Hashing | SHA-256 | Standard, fast, collision-resistant |
| Compression | gzip (zlib) | Universal, good ratio for JSON/text |
| Serialization | JSON | Inspectable, human-readable |
| CLI framework | clap (Rust) | Standard, well-maintained |
| Diff engine | Custom (text: Myers) | Need both text and structural diff |
| Config format | TOML | Standard for dev tools, readable |

---

## 10. Repository Layout

```
pearity/
├── Cargo.toml                      # Rust workspace
├── crates/
│   ├── pearity-core/               # Storage, hashing, Run model, diff, eval
│   ├── pearity-providers/          # Model provider adapters
│   ├── pearity-cli/                # CLI binary
│   ├── pearity-sdk-core/           # Shared SDK logic (FFI-friendly)
│   └── pearity-server/             # Axum HTTP server + embedded UI
├── sdks/
│   ├── python/                     # Python SDK (pip install pearity)
│   └── typescript/                 # TypeScript SDK (npm install pearity)
├── ui/                             # React SPA (built into pearity-server binary)
├── docs/                           # mdBook documentation site
├── specs/                          # Project specifications (this file)
├── scripts/                        # Build scripts (build-llms-full.py)
└── tests/
    ├── integration/                # Integration tests
    └── fixtures/                   # Sample runs for testing
```

---

## 11. Core Implementation Milestones

### M1: Storage + Data Model
- Run and Step types with serialization (serde)
- Content-addressed store: put, get, has, list
- SHA-256 hashing of runs and steps
- Gzip compression on write
- Ref store: branches, tags, promotions
- `pearity init` creates `.pearity/` directory
- Config parsing (TOML)

### M2: Run Capture + CLI Basics
- RunBuilder captures steps programmatically
- `pearity log` lists runs with timestamps, branches, tags
- `pearity show <id>` displays run details and step tree
- `pearity tag` and `pearity branch create`
- Run index for fast listing/filtering

### M3: Diff Engine
- Text diff (Myers algorithm) for model request/response
- Structural diff for JSON payloads
- Step tree alignment across runs
- `pearity diff <a> <b>` with colored terminal output

### M4: Provider Layer
- ModelProvider trait
- OpenAI provider (chat completions)
- Anthropic provider (messages API)
- Generic HTTP provider
- Request/response normalization + model presets

### M5: Replay Engine
- Frozen replay (no API calls, uses stored outputs)
- Live replay (re-executes, captures new run)
- Hybrid replay (selective re-execution)

### M6: Eval Framework
- Assertion, comparison, and scoring evals
- `pearity eval <id> --suite <name>`
- Eval report output (terminal + JSON)

### M7: Promotion + CI Integration
- `pearity promote <id> <stage>`
- Promotion gates (require eval pass before promote)
- Export formats (JSON, Markdown)
- Exit codes for CI

### M8: Python SDK
- `@pearity.trace` decorator
- `run_context()` context manager
- Auto-instrumentation (monkey-patch openai, anthropic)
- Git branch auto-detection
- PyPI-publishable package

### M9: TypeScript SDK
- Same API surface as Python SDK
- Git branch auto-detection
- npm-publishable package

---

## 12. Key Design Decisions

| Decision | Recommendation |
|----------|----------------|
| Run ID computation | Hash of (inputs + config + ordered step content hashes). Two runs with identical inputs, config, and outputs share the same ID. |
| Step matching for diff | By name first, fall back to index. |
| Nondeterminism handling | Flag when content hashes differ on replay. Semantic diff (LLM-based similarity) as optional eval. |
| Storage format for large responses | Separate blobs for any content > 4KB. Run manifest stays lightweight. |
| SDK ↔ Core communication | FFI for performance. Fall back to subprocess for languages without FFI bindings. |
| Redaction timing | Before storage (default). |

---

## 13. Non-Goals for v0

- **Pearity Language**: The optional language layer is explicitly deferred.
- **Remote storage backends**: S3/GCS adapters deferred. `Store` trait is designed for it.
- **Multi-user / collaboration**: Single-developer workflow first.
- **Real-time streaming capture**: Complete steps only. Streaming is a future enhancement.

---

## 14. Open Questions

1. **Trace format interop**: Should Pearity ingest/export OpenTelemetry spans?
2. **Git integration**: Should runs reference git commit SHAs for code versioning?
3. **Cost tracking**: Should Pearity maintain a price table per model, or rely on provider usage metadata?
4. **Partial run capture**: What happens if a run crashes mid-execution? Store partial runs with `status: "failed"`?
5. **Run size limits**: At what point should Pearity warn or refuse to store a run?

---

# Part II — Web UI

*Original: `pearity-web-ui-spec.md`*

---

## 15. Overview

Pearity ships a local web UI embedded directly in the CLI binary. No separate install, no Node runtime, no Docker — just `pearity ui` and a browser opens.

**Design reference:** GitHub's repository view, but for AI runs instead of commits. Minimal, fast, information-dense.

---

## 16. Delivery Architecture

```
Build time:
  ui/                          # React SPA source (Vite + React + Tailwind)
    src/
    dist/                      # npm run build outputs static files here

  crates/pearity-server/
    src/
      server.rs                # Axum HTTP server serves embedded assets + JSON API
      embed.rs                 # rust-embed asset serving + SPA fallback
      routes/                  # API route handlers
```

**How it works:**

1. Frontend is a React SPA built with Vite. Output is static HTML/JS/CSS in `ui/dist/`.
2. At compile time, `rust-embed` embeds `ui/dist/` into the Rust binary as static bytes.
3. `pearity ui` starts an Axum server on localhost that serves static assets and exposes `/api/...`.
4. The SPA talks to `/api/...` for all data. No WebSockets needed for v0.

**Result:** Single binary. `pearity ui` just works. Zero runtime dependencies.

---

## 17. CLI Command

```bash
pearity ui                    # Start UI on http://localhost:7700
pearity ui --port 8080        # Custom port
pearity ui --no-open          # Start server without opening browser
```

Reads `.pearity/` from the current working directory. Binds to `127.0.0.1` only. Runs until Ctrl+C.

---

## 18. Backend API (Axum)

### 18.1 Endpoints

```
GET  /api/runs                         # List runs (paginated, filterable)
     ?branch=main&tag=v1.0&limit=50&offset=0&sort=created_at:desc

GET  /api/runs/:id                     # Full run detail
GET  /api/runs/:id/steps               # Step tree for a run
GET  /api/runs/:id/steps/:step_id      # Single step detail

GET  /api/diff?a=:id&b=:id             # Diff between two runs

GET  /api/branches                     # List branches
GET  /api/tags                         # List tags
GET  /api/promotions                   # List promotion stages + current run

GET  /api/evals/:run_id                # Eval results for a run

POST /api/replay                       # Trigger a replay
     { "run_id": "...", "mode": "frozen|live|hybrid" }

POST /api/promote                      # Promote a run
     { "run_id": "...", "stage": "production" }

GET  /api/stats                        # Dashboard overview stats
     → { total_runs, runs_today, branches, models_used, total_cost_usd }
```

### 18.2 Response Format

```json
// List responses
{ "data": [...], "meta": { "total": 1247, "offset": 0, "limit": 50 } }

// Single-object responses
{ "data": { "id": "abc1234...", "branch": "main", ... } }

// Errors
{ "error": { "code": "not_found", "message": "Run abc1234 not found" } }
```

### 18.3 Implementation Notes

- All `GET` endpoints are read-only and hit `pearity-core` directly.
- Pagination via `limit`/`offset`. Default page size: 50.
- Run IDs can be full SHA-256 or unambiguous prefixes (minimum 7 chars), just like git.

---

## 19. Frontend Architecture

**Stack:** React 18 + Vite + Tailwind CSS + React Router + @tanstack/react-query

No component library. Tailwind utility classes only.

### 19.1 File Structure

```
ui/
├── package.json
├── vite.config.ts
├── tailwind.config.ts
├── index.html
└── src/
    ├── main.tsx
    ├── App.tsx
    ├── api/client.ts
    ├── components/
    │   ├── Layout.tsx           # Sidebar + top bar shell
    │   ├── RunList.tsx          # Paginated run table
    │   ├── RunDetail.tsx        # Single run metadata header
    │   ├── StepTree.tsx         # Collapsible step tree
    │   ├── StepDetail.tsx       # Model call / tool call detail panel
    │   ├── DiffView.tsx         # Side-by-side diff viewer
    │   ├── DiffSelector.tsx     # Pick two runs to diff
    │   ├── EvalReport.tsx       # Eval results table
    │   ├── BranchList.tsx       # Branch + promotion management
    │   ├── DashboardStats.tsx   # Overview stats cards
    │   ├── SearchBar.tsx        # Run search / filter
    │   ├── RunBadges.tsx        # Tags, branch, promotion badges
    │   ├── CodeBlock.tsx        # Syntax-highlighted JSON/text viewer
    │   ├── Skeleton.tsx         # Loading placeholders
    │   └── Toast.tsx            # Action result notifications
    ├── pages/
    │   ├── Dashboard.tsx        # / — stats + recent runs
    │   ├── Runs.tsx             # /runs — paginated list + filters
    │   ├── RunPage.tsx          # /runs/:id — run detail + step tree
    │   ├── DiffPage.tsx         # /diff?a=&b= — side-by-side diff
    │   ├── EvalsPage.tsx        # /evals/:runId — eval results
    │   └── BranchesPage.tsx     # /branches — branch + promotion management
    └── utils/
        ├── format.ts            # Date, hash truncation, cost formatting
        └── diff.ts              # Client-side diff rendering helpers
```

### 19.2 Routing

```typescript
<Routes>
  <Route path="/" element={<Dashboard />} />
  <Route path="/runs" element={<Runs />} />
  <Route path="/runs/:id" element={<RunPage />} />
  <Route path="/diff" element={<DiffPage />} />
  <Route path="/evals/:runId" element={<EvalsPage />} />
  <Route path="/branches" element={<BranchesPage />} />
</Routes>
```

---

## 20. UI Views

### A. Dashboard (`/`)

Top-level overview. Stats cards (total runs, today, branches, cost) + recent runs table (last 20).

**Data:** `GET /api/stats` + `GET /api/runs?limit=20&sort=created_at:desc`

### B. Run Explorer (`/runs`)

Paginated table of all runs. Filterable by branch, tag, model, date range.

Columns: Run ID (truncated hash) · Branch · Tags · Models used · Step count · Duration · Cost · Created · Status badges.

**Multi-select:** Checkboxes → "Compare" button navigates to `/diff?a=...&b=...`.

### C. Run Detail + Step Tree (`/runs/:id`)

Top section: run metadata (ID, branch, tags, timing, inputs summary, config).

Main section: collapsible step tree. Clicking a step opens a detail panel with full request/response payload, token usage, latency, cost, content hash, and provider fingerprint. Model calls rendered as a chat-style view with raw JSON toggle.

**Action buttons:** Replay (mode selection modal) · Diff with... · Promote.

### D. Side-by-Side Diff Viewer (`/diff?a=:id&b=:id`)

GitHub-style two-panel diff. Config changes highlighted with red/green. Text changes use word-level diff. Structural changes use JSON diff. Unchanged steps collapsed by default.

### E. Eval Results (`/evals/:run_id`)

Table: eval name · type · result (✅/❌/score) · details · metrics · baseline link.

### F. Branch + Promotion Management (`/branches`)

Two sections: Branches (name → latest run) and Promotions (stage → current run + promote action).

---

## 21. Design Guidelines

- **Color:** Neutral grays for chrome. Blue for actions. Green for additions/pass. Red for removals/fail.
- **Typography:** System font stack. Monospace for hashes, code, JSON.
- **Density:** Information-dense like GitHub.
- **Dark mode:** Tailwind `dark:` variants. `class` strategy. Toggle in sidebar footer.
- **Tables:** Zebra striping, sticky header. Truncate long values with tooltip.
- **Badges:** Branch: blue. Tag: purple. Promoted: green. Model: gray.
- **Timestamps:** Relative by default ("2m ago"), full ISO on hover.
- **Hashes:** 7 chars by default, full hash on hover. Monospace. Clickable.
- **Loading:** Skeleton loaders for all async data.
- **Empty states:** Helpful messages when no runs exist.
- **Responsiveness:** Desktop-first, minimum 1024px.

---

## 22. Build Pipeline

```bash
# Development (hot reload)
# Terminal 1: cargo run -p pearity-cli -- ui   (Axum on :7700)
# Terminal 2: cd ui && npm run dev              (Vite on :5173, proxies /api → :7700)

# Production build
cd ui && npm run build        # Outputs to ui/dist/
cargo build --release         # rust-embed bakes ui/dist/ into the binary
```

### Vite dev proxy config

```typescript
// ui/vite.config.ts
export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    proxy: { '/api': { target: 'http://localhost:7700', changeOrigin: true } },
  },
});
```

### rust-embed setup

```rust
#[derive(RustEmbed)]
#[folder = "../../ui/dist/"]
struct UiAssets;
```

SPA fallback: any non-`/api/` route serves `index.html`.

---

## 23. Web UI Milestones

### M-UI-1: API Server
- `pearity-server` crate with all GET/POST endpoints
- Pagination, filtering, sorting on `/api/runs`
- CORS configured for local dev
- Consistent error responses

### M-UI-2: Frontend
- All 6 pages implemented
- All 15 components implemented
- Dark mode toggle
- Empty states and loading skeletons

### M-UI-3: Bundling + `pearity ui` Command
- rust-embed embeds `ui/dist/` into CLI binary
- `pearity ui` starts Axum server and serves embedded SPA
- SPA fallback for all non-API routes
- `--port` / `--no-open` flags

---

# Part III — Documentation

*Original: `pearity-documentation-spec.md`*

---

## 24. Why This Matters

Most developers integrating Pearity won't read docs — their LLM will. The coding agent gets pasted a link or doc content, and has to figure out how to instrument an app in one shot.

**Goal:** A developer types "add Pearity tracing to my agent" into their coding assistant, the assistant reads our docs, and the generated code works on the first run.

---

## 25. Design Principles

1. **Copy-paste correctness** — Every code example is complete, runnable, and correct. No pseudocode, no `...` elision, no "you'll also need to configure X" buried elsewhere.
2. **Flat over deep** — Minimize pages a reader must combine to accomplish a task.
3. **Machine-readable structure** — Consistent document structure so LLMs can pattern-match.
4. **llms.txt compliance** — Single entry point at `docs/llms.txt`.
5. **No ambiguity in defaults** — Every config option documents its default.

---

## 26. Documentation Architecture

```
docs/
├── llms.txt                        # LLM entry point
├── llms-full.txt                   # All pages concatenated (generated, gitignored)
├── index.md
├── quickstart.md
├── concepts.md
├── sdk/
│   ├── python.md
│   ├── typescript.md
│   └── cli.md
├── configuration.md
├── providers.md
├── integration/
│   ├── langchain.md
│   ├── llamaindex.md
│   ├── openai-sdk.md
│   ├── anthropic-sdk.md
│   └── ci-cd.md
├── api/
│   ├── rest.md
│   └── data-model.md
└── examples/
    ├── basic-agent.md
    ├── multi-model.md
    ├── eval-pipeline.md
    └── replay-debug.md
```

Target: 15–20 pages total. A developer (or LLM) should never need more than 2 pages open simultaneously.

---

## 27. llms.txt Files

### 27.1 llms.txt

The concise entry point. Includes: one-sentence summary, links to all doc pages, install commands, and working Python/TypeScript usage examples.

Lives at `docs/llms.txt` (served at the docs root).

### 27.2 llms-full.txt

All doc pages concatenated in order with `====` section separators. Generated by `scripts/build-llms-full.py`.

Target size: under 80k tokens. Generated artifact; gitignored.

---

## 28. Page Templates

Five standard templates (detailed in original spec):

1. **SDK Reference** — Installation, setup, core API (each function with parameter table + example), complete examples, troubleshooting.
2. **Configuration Reference** — Minimal config, full config with all defaults, option tables for each `[section]`.
3. **CLI Reference** — Global flags table, per-command entry with flags table and example output.
4. **Integration Guide** — Before/after code comparison, "What Changed" bullets, verification steps.
5. **Example Page** — Complete runnable code, "Running It" with expected output, "What's Happening" explanation.

---

## 29. Writing Rules

### Code Examples
- Always complete (imports, initialization, and operation)
- Always annotated with language identifier (never bare ` ``` `)
- Always realistic variable names and prompts
- Show expected output after CLI commands
- Pin versions in install commands (`pip install "pearity>=0.1,<1.0"`)

### Prose
- First sentence of every page is a complete summary
- No forward references
- No assumed context — every page works in isolation
- Active voice, imperative mood for instructions
- Maximum 3 sentences between code blocks

### Tables
- Every parameter table: Name, Type, Required, Default, Description — in that order
- Default column never empty (use `—` for no default, `null` for null)

### Semantic Markers
- `> Blockquote` at page top: one-sentence summary
- `<!-- LLM-IMPORTANT: ... -->` HTML comments for critical pitfalls (invisible to humans, parsed by LLMs)
- `⚠️ WARNING:` for common mistakes
- `✅ CORRECT:` / `❌ WRONG:` for right vs. wrong patterns

### Anti-Patterns to Avoid
- `"See the configuration docs for details"` → inline the relevant options
- Partial imports → show complete imports every time
- `...` in code to elide sections → show full code or split into focused examples
- 3 ways to do the same thing without recommendation → show recommended way first

---

## 30. Concepts Page Requirements

Ten concepts, each with a 2-3 sentence definition, analogy, and minimal code/CLI example (in this order):

1. **Run** — Atomic unit. Analogy: git commit for execution traces.
2. **Step** — Execution tree node. Types: model_call, tool_call, computation.
3. **Content Hash** — SHA-256 of content. Two identical executions → same hash.
4. **Branch** — Named pointer to a Run. `main` is the default.
5. **Tag** — Immutable label on a Run.
6. **Model Preset** — Named config mapping to provider + model + params.
7. **Diff** — Structural comparison of two Runs.
8. **Replay** — Re-execute a Run. Modes: frozen, live, hybrid.
9. **Eval** — Test that checks properties of a Run.
10. **Promotion** — Moving a Run to a named stage (staging, production).

---

## 31. Build and Hosting

```bash
# Generate llms-full.txt
python scripts/build-llms-full.py docs/

# Build static site
mdbook build docs/

# Output: docs/book/ (static HTML, ready to deploy)
```

**Static site generator:** mdBook. Fast, single Rust binary, clean static HTML output.

### CI Checks (per docs PR)
- All code blocks have language annotations
- All parameter tables have Required and Default columns
- `llms-full.txt` is under 80k tokens
- No broken internal links
- Every page starts with a blockquote summary

---

## 32. Documentation Milestones

### M-DOCS-1: Core Docs (alongside Python SDK)
- `llms.txt` with quick install + usage
- `quickstart.md`, `concepts.md`, `sdk/python.md`, `configuration.md`, `providers.md`
- Build pipeline: static site + `llms-full.txt`

### M-DOCS-2: Full Coverage
- `sdk/typescript.md`, `sdk/cli.md`
- `api/rest.md`, `api/data-model.md`
- All 5 integration guides
- All 4 example pages
- CI checks passing

### M-DOCS-3: Validation and Iteration
- 10 real LLM integration tests (3 LLMs × 3-4 tasks each)
- Fix every failure by improving the relevant page
- Docs regression test suite
- Token count audit: `llms-full.txt` stays under 80k tokens
