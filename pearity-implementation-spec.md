# Pearity — Implementation Specification

## For: Coding Agent / Implementer

**Version:** 0.1.0-draft
**Status:** Initial implementation spec
**Source:** Pearity Executive Summary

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
│           Pearity Language (Optional)         │
│   run, step, tool, model, policy, result,       │
│   replay, diff, eval, promote                   │
├─────────────────────────────────────────────────┤
│           Pearity Core (Artifact Engine)      │
│   Run Store │ Trace Hashing │ Diff Engine │      │
│   Eval Framework │ Promotion │ Capabilities      │
├─────────────────────────────────────────────────┤
│           Provider Layer                         │
│   OpenAI │ Anthropic │ Bedrock │ HTTP │ Local    │
├─────────────────────────────────────────────────┤
│           Storage Layer                          │
│   Content-Addressed Store │ Dedup │ Compression  │
└─────────────────────────────────────────────────┘
```

**Implement bottom-up: Storage → Core → Provider Layer → CLI → Language (last).**

---

## 3. Implementation Phases

### Phase 1: Storage Layer + Run Data Model
### Phase 2: Pearity Core (Artifact Engine)
### Phase 3: Provider Abstraction + Model Rectification
### Phase 4: CLI + SDK Instrumentation
### Phase 5: Pearity Language (Optional, Future)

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

The core system wraps application execution and captures Runs.

```typescript
interface RunContext {
  // Start a new run
  startRun(inputs: ResolvedInputs, config: RunConfig): RunBuilder;
}

interface RunBuilder {
  // Record steps
  recordModelCall(preset: string, request: ModelRequest, response: ModelResponse): StepId;
  recordToolCall(name: string, request: unknown, response: unknown): StepId;
  recordComputation(description: string, input: unknown, output: unknown): StepId;

  // Nesting
  enterStep(name: string): void;
  exitStep(): void;

  // Finalize
  finalize(): Promise<Run>;
}
```

### 5.2 Structured Diff Engine

Diffs compare two Runs structurally.

```typescript
interface RunDiff {
  run_a: RunId;
  run_b: RunId;

  input_diff: InputDiff;           // Changes to inputs
  config_diff: ConfigDiff;         // Changes to model params, presets
  step_diffs: StepDiff[];          // Per-step diffs
  summary: DiffSummary;           // High-level summary
}

interface StepDiff {
  step_a?: StepId;                 // null if step is new in run_b
  step_b?: StepId;                 // null if step was removed in run_b
  type: "added" | "removed" | "modified" | "unchanged";

  // For model call diffs
  model_diff?: {
    request_diff: TextDiff;        // Prompt changes
    response_diff: TextDiff;       // Output changes
    config_changed: boolean;       // Temperature, model, etc.
    model_changed: boolean;        // Different model/provider
  };

  // For tool call diffs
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
  LIVE = "live",           // Re-execute everything against real providers
  FROZEN = "frozen",       // Use stored outputs only (no API calls)
  HYBRID = "hybrid"        // Selective: re-execute some steps, replay others
}

interface ReplayConfig {
  mode: ReplayMode;
  source_run: RunId;

  // For HYBRID mode: which steps to re-execute
  re_execute_steps?: StepId[];

  // Overrides for LIVE replay
  config_overrides?: Partial<RunConfig>;
  input_overrides?: Partial<ResolvedInputs>;
}

interface ReplayEngine {
  replay(config: ReplayConfig): Promise<Run>;
}
```

**Key behavior:**

- FROZEN replay must produce a new Run with identical content hashes for all steps.
- LIVE replay produces a new Run; content hashes will likely differ (nondeterminism).
- HYBRID replay re-executes specified steps, replays the rest from stored outputs.
- All replays record their `parent_id` pointing to the source run.

### 5.4 Evaluation Framework

Evals compare runs against expectations or baselines.

```typescript
interface EvalDefinition {
  name: string;
  description: string;
  type: "assertion" | "comparison" | "scoring";

  // For assertions: check properties of a single run
  assertion?: (run: Run) => EvalResult;

  // For comparisons: compare two runs
  comparison?: (baseline: Run, candidate: Run) => EvalResult;

  // For scoring: score a run's outputs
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

interface EvalSuite {
  name: string;
  evals: EvalDefinition[];
  run(target: RunId, baseline?: RunId): Promise<EvalReport>;
}
```

### 5.5 Promotion and Branching

```typescript
interface PromotionGate {
  // Promote a run to a named stage
  promote(runId: RunId, stage: string): Promise<void>;  // e.g., "staging", "production"

  // Get the currently promoted run for a stage
  getPromoted(stage: string): Promise<RunId | null>;

  // Promotion history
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

Controls what a run is allowed to do.

```typescript
interface CapabilityPolicy {
  name: string;

  // Allowed providers/models
  allowed_providers?: string[];
  allowed_models?: string[];

  // Budget constraints
  max_tokens_per_run?: number;
  max_cost_per_run?: number;
  max_steps_per_run?: number;

  // Tool access
  allowed_tools?: string[];
  denied_tools?: string[];

  // Data policies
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

All model interactions are normalized to a canonical format regardless of provider.

```typescript
interface ModelRequest {
  messages: Message[];
  model: string;                    // Resolved model ID
  parameters: ModelParams;
  tools?: ToolDefinition[];
  system?: string;
  metadata?: Record<string, unknown>;
}

interface Message {
  role: "system" | "user" | "assistant" | "tool";
  content: string | ContentBlock[];
  tool_call_id?: string;
  tool_calls?: ToolCall[];
}

interface ModelResponse {
  content: string | ContentBlock[];
  tool_calls?: ToolCall[];
  finish_reason: "stop" | "tool_use" | "length" | "error";
  usage: TokenUsage;
  model: string;
  fingerprint: string;              // Provider-specific version fingerprint
  raw_response?: unknown;           // Original provider response (optional, for debugging)
}

interface ModelParams {
  temperature?: number;
  top_p?: number;
  max_tokens?: number;
  stop_sequences?: string[];
  [key: string]: unknown;           // Provider-specific params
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

  // Execute a model call
  complete(request: ModelRequest): Promise<ModelResponse>;

  // Stream a model call (optional)
  stream?(request: ModelRequest): AsyncIterable<ModelResponseChunk>;

  // Check model availability
  listModels(): Promise<string[]>;

  // Provider-specific fingerprinting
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

### 6.5 Built-in Providers to Implement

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
# Initialize a project
pearity init

# Capture a run (wraps a command)
pearity run -- python my_agent.py --input "hello"

# List runs
pearity log                              # All runs
pearity log --branch main                # Branch filter
pearity log --tag v1.0                   # Tag filter
pearity log --last 10                    # Recent runs

# Inspect a run
pearity show <run-id>                    # Full run details
pearity show <run-id> --steps            # Step tree
pearity show <run-id> --step <step-id>   # Single step detail

# Diff two runs
pearity diff <run-a> <run-b>
pearity diff <run-a> <run-b> --summary   # High-level only
pearity diff <run-a> <run-b> --step <n>  # Specific step

# Replay
pearity replay <run-id>                  # Live replay
pearity replay <run-id> --frozen         # Frozen replay
pearity replay <run-id> --hybrid --re-execute step-3,step-5

# Evaluate
pearity eval <run-id> --suite my_evals
pearity eval <run-id> --baseline <baseline-run-id>

# Branch and promote
pearity branch create experiment/new-prompt <run-id>
pearity branch list
pearity promote <run-id> staging
pearity promote <run-id> production

# Tag
pearity tag <run-id> v1.0

# Export
pearity export <run-id> --format json
pearity export <run-id> --format markdown
```

### 7.2 SDK Instrumentation (Python)

The SDK wraps existing code with minimal changes.

```python
import pearity

# Option A: Decorator-based capture
@pearity.trace
def my_agent(query: str) -> str:
    response = pearity.model("strong").complete(
        messages=[{"role": "user", "content": query}]
    )
    result = pearity.tool("search").call(query=response.content)
    return result

# Option B: Context manager
with pearity.run(inputs={"query": "hello"}) as run:
    response = run.model("fast").complete(
        messages=[{"role": "user", "content": "hello"}]
    )
    run.record_step("post_process", input=response, output=processed)

# Option C: Monkey-patching (zero code changes)
pearity.instrument()  # Patches openai, anthropic, etc.
# ... existing code runs as normal, calls are captured ...
```

### 7.3 SDK Instrumentation (TypeScript/Node)

```typescript
import { pearity } from 'pearity';

// Decorator-based
const agent = pearity.trace(async (query: string) => {
  const response = await pearity.model("strong").complete({
    messages: [{ role: "user", content: query }],
  });
  return response.content;
});

// Context manager style
const run = await pearity.startRun({ inputs: { query: "hello" } });
try {
  const response = await run.model("fast").complete({ ... });
  run.recordStep("process", { input: response, output: result });
} finally {
  await run.finalize();
}

// Auto-instrument
pearity.instrument(); // Patches fetch, openai, anthropic SDKs
```

---

## 8. Configuration

### 8.1 Project Configuration

```toml
# .pearity/config.toml

[project]
name = "my-ai-app"
version = "0.1.0"

[storage]
backend = "local"                   # "local" | "s3" | "gcs"
path = ".pearity"                # Local storage path
compression = "gzip"
dedup = true

[defaults]
branch = "main"
replay_mode = "frozen"

[privacy]
# Redaction rules applied before storage
[[privacy.redactions]]
pattern = "\\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Z|a-z]{2,}\\b"
replacement = "[REDACTED_EMAIL]"
applies_to = ["inputs", "model_request", "model_response"]

[[privacy.redactions]]
pattern = "\\b\\d{3}-\\d{2}-\\d{4}\\b"
replacement = "[REDACTED_SSN]"
applies_to = ["inputs", "model_request", "model_response"]

[capabilities.default]
max_tokens_per_run = 100000
max_cost_per_run = 5.00
max_steps_per_run = 50
allowed_tools = ["search", "calculator"]
```

---

## 9. Technology Choices

### Recommended Stack

| Component | Choice | Rationale |
|-----------|--------|-----------|
| **Primary language** | Rust | Performance for hashing, diffing, storage. CLI speed. |
| **SDK bindings** | Python + TypeScript | The two dominant AI dev ecosystems |
| **Storage (local)** | Filesystem (content-addressed) | Simple, no dependencies, git-like |
| **Storage (remote)** | S3-compatible | Standard, cheap, widely available |
| **Hashing** | SHA-256 | Standard, fast, collision-resistant |
| **Compression** | gzip (zlib) | Universal, good ratio for JSON/text |
| **Serialization** | JSON (runs) + MessagePack (blobs) | JSON for inspectability, msgpack for large payloads |
| **CLI framework** | clap (Rust) | Standard, well-maintained |
| **Diff engine** | Custom (text: Myers, structural: JSON patch) | Need both text and structural diff |
| **Config format** | TOML | Standard for dev tools, readable |

### Acceptable Alternatives

- **Go** instead of Rust (faster to ship, slightly worse perf).
- **SQLite** for run index instead of flat files (better querying, single-file).
- **Python CLI** for v0 prototype (ship faster, rewrite later).

---

## 10. Data Flow: End-to-End Example

```
Developer runs: pearity run -- python agent.py --query "summarize this doc"

1. CLI reads .pearity/config.toml
2. CLI starts RunBuilder with resolved inputs
3. CLI spawns `python agent.py` with instrumentation
4. Agent code hits pearity.model("strong").complete(...)
   a. Preset "strong" resolved → Anthropic, claude-sonnet-4-20250514, temp=0
   b. Request normalized to canonical ModelRequest
   c. Provider adapter sends to Anthropic API
   d. Response normalized to canonical ModelResponse
   e. Step recorded: model_call with request, response, fingerprint, usage
5. Agent code hits pearity.tool("search").call(...)
   a. Tool call recorded: request + response + timing
6. Agent returns result
7. RunBuilder.finalize():
   a. Compute content hashes for all steps
   b. Compute Run ID (hash of all content hashes + inputs + config)
   c. Store blobs to .pearity/objects/
   d. Write run manifest to .pearity/runs/<id>.json
   e. Update branch ref (.pearity/refs/branches/main → <id>)
8. CLI prints: Run captured: <id> (14 steps, 2 model calls, 1 tool call, $0.003)
```

---

## 11. File Structure (Repository Layout)

```
pearity/
├── Cargo.toml                      # Rust workspace
├── crates/
│   ├── pearity-core/            # Storage, hashing, Run model, diff, eval
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── run.rs              # Run + Step data model
│   │   │   ├── store.rs            # Content-addressed store
│   │   │   ├── refs.rs             # Branch, tag, promotion refs
│   │   │   ├── diff.rs             # Diff engine
│   │   │   ├── replay.rs           # Replay engine
│   │   │   ├── eval.rs             # Eval framework
│   │   │   ├── hash.rs             # SHA-256 content hashing
│   │   │   ├── redact.rs           # Privacy/redaction
│   │   │   └── config.rs           # Config parsing
│   │   └── Cargo.toml
│   ├── pearity-providers/       # Model provider adapters
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── traits.rs           # ModelProvider trait
│   │   │   ├── canonical.rs        # ModelRequest/ModelResponse types
│   │   │   ├── openai.rs
│   │   │   ├── anthropic.rs
│   │   │   ├── http.rs             # Generic HTTP provider
│   │   │   ├── local.rs            # Local model (subprocess)
│   │   │   └── bedrock.rs
│   │   └── Cargo.toml
│   ├── pearity-cli/             # CLI binary
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── commands/
│   │   │   │   ├── init.rs
│   │   │   │   ├── run.rs
│   │   │   │   ├── log.rs
│   │   │   │   ├── show.rs
│   │   │   │   ├── diff.rs
│   │   │   │   ├── replay.rs
│   │   │   │   ├── eval.rs
│   │   │   │   ├── branch.rs
│   │   │   │   ├── promote.rs
│   │   │   │   ├── tag.rs
│   │   │   │   └── export.rs
│   │   │   └── output.rs           # Terminal formatting
│   │   └── Cargo.toml
│   └── pearity-sdk-core/        # Shared SDK logic (FFI-friendly)
│       ├── src/
│       │   ├── lib.rs
│       │   ├── context.rs          # RunBuilder, step recording
│       │   └── instrument.rs       # Auto-instrumentation hooks
│       └── Cargo.toml
├── sdks/
│   ├── python/
│   │   ├── pearity/
│   │   │   ├── __init__.py
│   │   │   ├── core.py             # Run capture, context manager
│   │   │   ├── model.py            # Model preset interface
│   │   │   ├── tool.py             # Tool recording
│   │   │   ├── decorators.py       # @trace decorator
│   │   │   ├── instrument.py       # Monkey-patching
│   │   │   └── _native.py          # Rust FFI bindings (PyO3)
│   │   ├── pyproject.toml
│   │   └── tests/
│   └── typescript/
│       ├── src/
│       │   ├── index.ts
│       │   ├── core.ts
│       │   ├── model.ts
│       │   ├── tool.ts
│       │   ├── instrument.ts
│       │   └── native.ts           # Rust FFI bindings (napi-rs)
│       ├── package.json
│       └── tests/
├── tests/
│   ├── integration/
│   └── fixtures/                   # Sample runs for testing
└── docs/
```

---

## 12. Milestones and Acceptance Criteria

### M1: Storage + Data Model (Week 1-2)

- [ ] `Run` and `Step` types fully defined with serialization (serde)
- [ ] Content-addressed store: `put`, `get`, `has`, `list`
- [ ] SHA-256 hashing of runs and steps
- [ ] Gzip compression on write
- [ ] Ref store: branches, tags, promotions (read/write)
- [ ] `pearity init` creates `.pearity/` directory
- [ ] Config parsing (TOML)
- [ ] **Test:** Write a run, read it back, verify content hash matches

### M2: Run Capture + CLI Basics (Week 3-4)

- [ ] `RunBuilder` captures steps programmatically
- [ ] `pearity log` lists runs with timestamps, branches, tags
- [ ] `pearity show <id>` displays run details and step tree
- [ ] `pearity tag <id> <name>` and `pearity branch create <name> <id>`
- [ ] Run index for fast listing/filtering
- [ ] **Test:** Capture a multi-step run, list it, show it, tag it

### M3: Diff Engine (Week 5-6)

- [ ] Text diff (Myers algorithm) for model request/response content
- [ ] Structural diff for JSON payloads
- [ ] Step tree alignment (match steps across runs)
- [ ] `pearity diff <a> <b>` with colored terminal output
- [ ] Diff summary generation
- [ ] **Test:** Diff two runs with known differences, verify output

### M4: Provider Layer (Week 6-8)

- [ ] `ModelProvider` trait defined
- [ ] OpenAI provider (chat completions)
- [ ] Anthropic provider (messages API)
- [ ] Generic HTTP provider
- [ ] Request/response normalization to canonical format
- [ ] Model preset resolution from config
- [ ] Fingerprint extraction from provider responses
- [ ] **Test:** Same prompt through 2 providers, verify canonical format matches

### M5: Replay Engine (Week 8-9)

- [ ] Frozen replay (no API calls, uses stored outputs)
- [ ] Live replay (re-executes, captures new run)
- [ ] Hybrid replay (selective re-execution)
- [ ] `pearity replay <id> --frozen|--live|--hybrid`
- [ ] **Test:** Frozen replay produces identical content hashes

### M6: Eval Framework (Week 9-10)

- [ ] Assertion evals (property checks on single run)
- [ ] Comparison evals (baseline vs candidate)
- [ ] Scoring evals (numeric scores)
- [ ] `pearity eval <id> --suite <name>`
- [ ] Eval report output (terminal + JSON)
- [ ] **Test:** Run eval suite, verify pass/fail reporting

### M7: Promotion + CI Integration (Week 10-11)

- [ ] `pearity promote <id> <stage>`
- [ ] Promotion gates (require eval pass before promote)
- [ ] Export formats (JSON, Markdown)
- [ ] Exit codes for CI (0 = pass, 1 = fail)
- [ ] **Test:** Promote a run, verify ref updated; fail promotion on eval failure

### M8: Python SDK (Week 11-13)

- [ ] `@pearity.trace` decorator captures runs
- [ ] `pearity.model("preset")` for model calls
- [ ] `pearity.tool("name")` for tool calls
- [ ] Context manager API
- [ ] Auto-instrumentation (monkey-patch openai, anthropic)
- [ ] PyPI-publishable package
- [ ] **Test:** Instrument a real agent script, verify run captured correctly

### M9: TypeScript SDK (Week 13-14)

- [ ] Same API surface as Python SDK
- [ ] npm-publishable package
- [ ] **Test:** Instrument a real Node.js agent, verify run captured

---

## 13. Key Design Decisions to Make Early

| Decision | Options | Recommendation |
|----------|---------|----------------|
| Run ID computation | Hash of all content vs. hash of inputs+config+step-hashes | Hash of (inputs + config + ordered step content hashes). Two runs with identical inputs, config, and outputs should have the same ID. |
| Step matching for diff | By index, by name, by content similarity | By name first, fall back to index. Allow user-provided step names for stable matching. |
| Nondeterminism handling | Ignore, flag, semantic diff | Flag when content hashes differ on replay. Offer semantic diff (LLM-based similarity) as optional eval. |
| Storage format for large responses | Inline in run JSON, separate blobs | Separate blobs for any content > 4KB. Run manifest stays lightweight. |
| SDK ↔ Core communication | FFI (PyO3/napi), subprocess, HTTP | FFI for performance. Fall back to subprocess (`pearity record-step ...`) for languages without FFI bindings. |
| Redaction timing | Before storage, on read, configurable | Before storage (default). Once written, data is already redacted. Offer "redact on read" mode for cases where raw storage is needed. |

---

## 14. Non-Goals for v0

- **Pearity Language**: The optional language layer is explicitly deferred. Core + CLI + SDKs first.
- **Remote storage backends**: S3/GCS adapters are deferred. Design the `Store` trait now, implement local-only.
- **Web UI / Dashboard**: CLI-first. Web UI is a future product surface.
- **Multi-user / collaboration**: Single-developer workflow first.
- **Real-time streaming capture**: Capture complete steps only. Streaming step recording is a future enhancement.

---

## 15. Open Questions

1. **Trace format interop**: Should Pearity ingest/export OpenTelemetry spans? This would ease adoption for teams already using OTel.
2. **Git integration**: Should `.pearity/` live inside a git repo? Should runs reference git commit SHAs for code versioning?
3. **Cost tracking**: How precise should cost estimation be? Should Pearity maintain a price table per model, or rely on provider usage metadata?
4. **Partial run capture**: What happens if a run crashes mid-execution? Store partial runs with a `status: "failed"` flag?
5. **Run size limits**: At what point should Pearity warn or refuse to store a run? (e.g., 100MB+ response payloads)
