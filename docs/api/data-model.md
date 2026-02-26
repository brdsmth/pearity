# Pearity Data Model Reference

> Complete JSON schemas for every Pearity data type: Run, Step (all three variants), RunIndexEntry, RunDiff, and EvalReport — with field tables and annotated examples.

<!-- LLM-IMPORTANT: All IDs (run IDs, step IDs, content hashes) are SHA-256 hex strings (64 characters). The API accepts 7+ character prefixes for ID parameters. Timestamps are ISO 8601 UTC strings. -->

## Run

A Run is the top-level record of one execution of your AI system. It contains an ordered list of step IDs, timing and cost aggregates, and the inputs and config that describe what was executed.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `id` | `string` | SHA-256 hex content address of this run record. 64 characters. |
| `created_at` | `string` | ISO 8601 UTC timestamp when `finalize()` was called. |
| `inputs` | `object` | Arbitrary key-value inputs passed to the run. Stored exactly as provided. |
| `config` | `object` | `{ "name": string }` — the agent or pipeline name. Optionally includes `"preset": string`. |
| `steps` | `string[]` | Ordered array of step IDs (SHA-256 hex). Steps appear in the order they were recorded. |
| `branch` | `string` | Branch name this run is associated with. |
| `tags` | `string[]` | Immutable tag strings attached to this run. Empty array if none. |
| `status` | `string` | `"complete"` when `finalize()` succeeded. `"failed"` if the run was recorded with an error. |
| `timing` | `object` | Aggregate timing and cost. See sub-fields below. |
| `timing.wall_ms` | `integer` | Total wall-clock duration of the run in milliseconds. |
| `timing.prompt_tokens` | `integer` | Sum of prompt tokens across all model call steps. |
| `timing.completion_tokens` | `integer` | Sum of completion tokens across all model call steps. |
| `timing.total_tokens` | `integer` | `prompt_tokens + completion_tokens`. |
| `timing.cost_estimate_usd` | `number` | Sum of `costUsd` values across all model call steps. |
| `content_hashes` | `object` | Map from step ID to the content hash of that step's request+response blob. Used for deduplication. |
| `provider_fingerprint` | `string` | Concatenated provider fingerprints from all model calls. Empty string if none were recorded. |
| `parameter_config` | `object` | Reserved for future use. Always `{}` in current version. |
| `tool_schema_hash` | `string` | SHA-256 hash of the union of all tool schemas used in this run. Empty string if no tool calls were made. |
| `capability_scope` | `string[]` | Reserved for future use. Always `[]` in current version. |

### Complete JSON Example

```json
{
  "id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
  "created_at": "2024-01-15T10:30:00Z",
  "inputs": {
    "query": "Summarize the Q3 earnings report"
  },
  "config": {
    "name": "my-agent"
  },
  "steps": [
    "step1111step1111step1111step1111step1111step1111step1111step1111",
    "step2222step2222step2222step2222step2222step2222step2222step2222",
    "step3333step3333step3333step3333step3333step3333step3333step3333"
  ],
  "branch": "main",
  "tags": ["eval-passed"],
  "status": "complete",
  "timing": {
    "wall_ms": 2100,
    "prompt_tokens": 150,
    "completion_tokens": 85,
    "total_tokens": 235,
    "cost_estimate_usd": 0.0023
  },
  "content_hashes": {
    "step1111step1111step1111step1111step1111step1111step1111step1111": "contenthash1aaabbbccc",
    "step2222step2222step2222step2222step2222step2222step2222step2222": "contenthash2dddeeefff",
    "step3333step3333step3333step3333step3333step3333step3333step3333": "contenthash3ggghhh111"
  },
  "provider_fingerprint": "",
  "parameter_config": {},
  "tool_schema_hash": "",
  "capability_scope": []
}
```

---

## Step — model_call Variant

A Step record for a single LLM completion call. The `step_type` is `"model_call"` and the `model_call` field is populated. `tool_call` and `computation` are `null`.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `id` | `string` | SHA-256 hex content address of this step. 64 characters. |
| `name` | `string` | Human-readable name in the form `"model_call:<preset>"`, e.g. `"model_call:fast"`. |
| `step_type` | `string` | Always `"model_call"` for this variant. |
| `started_at` | `string` | ISO 8601 UTC timestamp when the step began. |
| `ended_at` | `string` | ISO 8601 UTC timestamp when the step completed. |
| `children` | `string[]` | IDs of child steps, for nested execution trees. Empty array in most cases. |
| `content_hash` | `string` | SHA-256 hash of the combined request+response content. Used for deduplication and diff detection. |
| `model_call` | `object` | Model call details. See sub-fields below. |
| `model_call.preset` | `string` | Preset name passed to `recordModelCall`. |
| `model_call.request_hash` | `string` | SHA-256 hash of the stored request blob. |
| `model_call.response_hash` | `string` | SHA-256 hash of the stored response blob. |
| `model_call.provider` | `string` | Provider name, e.g. `"openai"`, `"anthropic"`. Empty string if not provided. |
| `model_call.model_id` | `string` | Model identifier, e.g. `"gpt-4o-mini"`. Empty string if not provided. |
| `model_call.fingerprint` | `string` | Provider-supplied response fingerprint. Empty string if not provided. |
| `model_call.usage` | `object` | Token usage. |
| `model_call.usage.prompt_tokens` | `integer` | Input tokens consumed. |
| `model_call.usage.completion_tokens` | `integer` | Output tokens generated. |
| `model_call.usage.total_tokens` | `integer` | `prompt_tokens + completion_tokens`. |
| `tool_call` | `null` | Always `null` for model_call steps. |
| `computation` | `null` | Always `null` for model_call steps. |

### Complete JSON Example

```json
{
  "id": "step1111step1111step1111step1111step1111step1111step1111step1111",
  "name": "model_call:fast",
  "step_type": "model_call",
  "started_at": "2024-01-15T10:30:00.000Z",
  "ended_at": "2024-01-15T10:30:00.600Z",
  "children": [],
  "content_hash": "contenthash1aaabbbccc",
  "model_call": {
    "preset": "fast",
    "request_hash": "reqhash111aaa222bbb",
    "response_hash": "reshash111aaa222bbb",
    "provider": "openai",
    "model_id": "gpt-4o-mini",
    "fingerprint": "",
    "usage": {
      "prompt_tokens": 85,
      "completion_tokens": 42,
      "total_tokens": 127
    }
  },
  "tool_call": null,
  "computation": null
}
```

---

## Step — tool_call Variant

A Step record for a single tool invocation. The `step_type` is `"tool_call"` and the `tool_call` field is populated. `model_call` and `computation` are `null`.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `id` | `string` | SHA-256 hex content address. 64 characters. |
| `name` | `string` | Human-readable name in the form `"tool_call:<tool-name>"`, e.g. `"tool_call:web_search"`. |
| `step_type` | `string` | Always `"tool_call"` for this variant. |
| `started_at` | `string` | ISO 8601 UTC start timestamp. |
| `ended_at` | `string` | ISO 8601 UTC end timestamp. |
| `children` | `string[]` | IDs of child steps. Empty array in most cases. |
| `content_hash` | `string` | SHA-256 hash of the combined request+response content. |
| `model_call` | `null` | Always `null` for tool_call steps. |
| `tool_call` | `object` | Tool call details. See sub-fields below. |
| `tool_call.name` | `string` | Tool name as passed to `recordToolCall`. |
| `tool_call.request_hash` | `string` | SHA-256 hash of the stored request blob. |
| `tool_call.response_hash` | `string` | SHA-256 hash of the stored response blob. |
| `tool_call.duration_ms` | `integer` | Duration of the tool call in milliseconds. `0` if not provided. |
| `computation` | `null` | Always `null` for tool_call steps. |

### Complete JSON Example

```json
{
  "id": "step2222step2222step2222step2222step2222step2222step2222step2222",
  "name": "tool_call:web_search",
  "step_type": "tool_call",
  "started_at": "2024-01-15T10:30:00.700Z",
  "ended_at": "2024-01-15T10:30:01.000Z",
  "children": [],
  "content_hash": "contenthash2dddeeefff",
  "model_call": null,
  "tool_call": {
    "name": "web_search",
    "request_hash": "reqhash222ccc333ddd",
    "response_hash": "reshash222ccc333ddd",
    "duration_ms": 300
  },
  "computation": null
}
```

---

## Step — computation Variant

A Step record for a deterministic computation step. The `step_type` is `"computation"` and the `computation` field is populated. `model_call` and `tool_call` are `null`.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `id` | `string` | SHA-256 hex content address. 64 characters. |
| `name` | `string` | Human-readable name in the form `"computation:<description>"`, e.g. `"computation:format-output"`. |
| `step_type` | `string` | Always `"computation"` for this variant. |
| `started_at` | `string` | ISO 8601 UTC start timestamp. Set to the time `recordComputation` was called. |
| `ended_at` | `string` | ISO 8601 UTC end timestamp. Same as `started_at` for computations (no async duration). |
| `children` | `string[]` | IDs of child steps. Empty array in most cases. |
| `content_hash` | `string` | SHA-256 hash of the combined input+output content. |
| `model_call` | `null` | Always `null` for computation steps. |
| `tool_call` | `null` | Always `null` for computation steps. |
| `computation` | `object` | Computation details. See sub-fields below. |
| `computation.description` | `string` | Description string passed to `recordComputation`. |
| `computation.input_hash` | `string` | SHA-256 hash of the stored input blob. Empty string if no input was provided. |
| `computation.output_hash` | `string` | SHA-256 hash of the stored output blob. Empty string if no output was provided. |

### Complete JSON Example

```json
{
  "id": "step3333step3333step3333step3333step3333step3333step3333step3333",
  "name": "computation:format-output",
  "step_type": "computation",
  "started_at": "2024-01-15T10:30:02.200Z",
  "ended_at": "2024-01-15T10:30:02.200Z",
  "children": [],
  "content_hash": "contenthash3ggghhh111",
  "model_call": null,
  "tool_call": null,
  "computation": {
    "description": "format-output",
    "input_hash": "inputhash333eee444fff",
    "output_hash": "outputhash333ggg555hhh"
  }
}
```

---

## RunIndexEntry

A lightweight summary of a run used in list responses (`GET /api/runs`). Contains the fields needed to display a run in a list or table without loading the full run record and all its steps.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `id` | `string` | Full SHA-256 hex run ID. |
| `created_at` | `string` | ISO 8601 UTC creation timestamp. |
| `branch` | `string` | Branch name. |
| `tags` | `string[]` | Tags attached to this run. |
| `config` | `object` | `{ "name": string }` run config. |
| `step_count` | `integer` | Total number of steps in the run. |
| `timing` | `object` | Subset of timing fields: `wall_ms`, `total_tokens`, `cost_estimate_usd`. |
| `status` | `string` | `"complete"` or `"failed"`. |

### Complete JSON Example

```json
{
  "id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
  "created_at": "2024-01-15T10:30:00Z",
  "branch": "main",
  "tags": ["eval-passed"],
  "config": { "name": "my-agent" },
  "step_count": 3,
  "timing": {
    "wall_ms": 2100,
    "total_tokens": 235,
    "cost_estimate_usd": 0.0023
  },
  "status": "complete"
}
```

---

## RunDiff

The result of comparing two runs. Contains a per-step comparison and aggregate delta values for tokens and cost.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `run_a` | `string` | Full ID of the baseline run. |
| `run_b` | `string` | Full ID of the candidate run. |
| `inputs_changed` | `boolean` | `true` if the `inputs` objects differ between the two runs. |
| `config_changed` | `boolean` | `true` if the `config` objects differ. |
| `step_count_a` | `integer` | Number of steps in run A. |
| `step_count_b` | `integer` | Number of steps in run B. |
| `steps` | `StepDiff[]` | Array of per-step comparison results. See StepDiff below. |
| `token_delta` | `object` | Token counts (run B minus run A): `{ "prompt": N, "completion": N, "total": N }`. |
| `cost_delta_usd` | `number` | Cost in USD (run B minus run A). Negative means run B was cheaper. |

**StepDiff fields:**

| Name | Type | Description |
|------|------|-------------|
| `index` | `integer` | 0-based position of the step in the run's step list. |
| `name` | `string` | Step name from the run that had this step. |
| `status` | `string` | `"unchanged"`: same content in both runs. `"changed"`: different content hashes. `"added"`: present in run B but not A. `"removed"`: present in run A but not B. |
| `content_hash_a` | `string \| null` | Content hash from run A. `null` if the step was added (not in A). |
| `content_hash_b` | `string \| null` | Content hash from run B. `null` if the step was removed (not in B). |

### Complete JSON Example

```json
{
  "run_a": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
  "run_b": "def5678adef5678adef5678adef5678adef5678adef5678adef5678adef5678a",
  "inputs_changed": false,
  "config_changed": false,
  "step_count_a": 3,
  "step_count_b": 2,
  "steps": [
    {
      "index": 0,
      "name": "model_call:fast",
      "status": "changed",
      "content_hash_a": "contenthash1aaabbbccc",
      "content_hash_b": "contenthash1zzzyyy111"
    },
    {
      "index": 1,
      "name": "tool_call:web_search",
      "status": "unchanged",
      "content_hash_a": "contenthash2dddeeefff",
      "content_hash_b": "contenthash2dddeeefff"
    },
    {
      "index": 2,
      "name": "model_call:accurate",
      "status": "removed",
      "content_hash_a": "contenthash3ggghhh111",
      "content_hash_b": null
    }
  ],
  "token_delta": { "prompt": -58, "completion": -44, "total": -102 },
  "cost_delta_usd": -0.0014
}
```

---

## EvalReport

The result of running evaluations against a run. Contains individual check results and an optional aggregate score.

### Field Table

| Name | Type | Description |
|------|------|-------------|
| `run_id` | `string` | Full SHA-256 hex ID of the evaluated run. |
| `passed` | `boolean` | `true` if all checks passed. `false` if any check failed. |
| `score` | `number \| null` | Aggregate score from `0.0` to `1.0` if a scoring eval was run. `null` if no scoring eval was included. |
| `checks` | `EvalCheck[]` | Individual check results. See EvalCheck below. |
| `evaluated_at` | `string` | ISO 8601 UTC timestamp when the eval was run. |

**EvalCheck fields:**

| Name | Type | Description |
|------|------|-------------|
| `name` | `string` | Name of the check, e.g. `"token_budget"`, `"step_count"`, `"cost_budget"`, or a custom name. |
| `passed` | `boolean` | Whether this individual check passed. |
| `message` | `string` | Human-readable explanation of the check result. |

### Complete JSON Example

```json
{
  "run_id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
  "passed": true,
  "score": 0.94,
  "checks": [
    {
      "name": "token_budget",
      "passed": true,
      "message": "Total tokens 235 is within budget of 500"
    },
    {
      "name": "step_count",
      "passed": true,
      "message": "Step count 3 is within limit of 10"
    },
    {
      "name": "cost_budget",
      "passed": true,
      "message": "Cost $0.0023 is within budget of $0.01"
    },
    {
      "name": "response_quality",
      "passed": true,
      "message": "Quality score 0.94 meets threshold 0.80"
    }
  ],
  "evaluated_at": "2024-01-15T10:30:05Z"
}
```
