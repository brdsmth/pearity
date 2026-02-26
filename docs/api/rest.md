# Pearity REST API Reference

> Complete reference for every REST API endpoint served by `pearity ui`, including query parameters, request bodies, response schemas, and curl examples.

<!-- LLM-IMPORTANT: The REST API is served at http://localhost:7700/api by default. Start it with `pearity ui`. All responses use the envelope { "data": <T> } or { "data": <T>, "meta": { "total": N, "offset": N, "limit": N } } for paginated lists. Errors use { "error": { "message": "..." } }. -->

## Base URL

```
http://localhost:7700/api
```

Start the server with:

```bash
pearity ui --port 7700
```

## Response Envelopes

Every successful response wraps its payload in a `data` field:

```json
{ "data": <T> }
```

Paginated list responses include a `meta` field:

```json
{
  "data": [ ... ],
  "meta": { "total": 42, "offset": 0, "limit": 20 }
}
```

Every error response uses:

```json
{ "error": { "message": "Run not found: xyz9999" } }
```

HTTP status codes follow standard conventions: `200` for success, `400` for bad request, `404` for not found, `500` for server error.

---

## Endpoints

### GET /api/runs

Returns a paginated list of runs, sorted and optionally filtered by branch, tag, or date.

**Query Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `branch` | `string` | No | All branches | Filter to runs on this branch name. |
| `tag` | `string` | No | No filter | Filter to runs with this tag. |
| `limit` | `integer` | No | `50` | Maximum number of runs to return. Maximum value: `500`. |
| `offset` | `integer` | No | `0` | Number of runs to skip (for pagination). |
| `sort` | `string` | No | `created_at:desc` | Sort field and direction. Allowed values: `created_at:desc`, `created_at:asc`, `cost:desc`, `cost:asc`. |

**Response Schema:**

`data` is an array of Run index entries. Each entry contains:

| Field | Type | Description |
|-------|------|-------------|
| `id` | `string` | Full SHA-256 hex run ID. |
| `created_at` | `string` | ISO 8601 timestamp. |
| `branch` | `string` | Branch name. |
| `tags` | `string[]` | Array of tag strings. |
| `config` | `object` | `{ "name": string }` run config. |
| `step_count` | `integer` | Number of steps in this run. |
| `timing` | `object` | `{ "wall_ms", "total_tokens", "cost_estimate_usd" }`. |
| `status` | `string` | `"complete"` or `"failed"`. |

**curl Example:**

```bash
curl -s "http://localhost:7700/api/runs?branch=main&limit=3" | jq .
```

```json
{
  "data": [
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
    },
    {
      "id": "def5678adef5678adef5678adef5678adef5678adef5678adef5678adef5678a",
      "created_at": "2024-01-15T09:15:00Z",
      "branch": "main",
      "tags": [],
      "config": { "name": "my-agent" },
      "step_count": 2,
      "timing": {
        "wall_ms": 980,
        "total_tokens": 133,
        "cost_estimate_usd": 0.0009
      },
      "status": "complete"
    },
    {
      "id": "ghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012b",
      "created_at": "2024-01-15T07:00:00Z",
      "branch": "main",
      "tags": ["production"],
      "config": { "name": "my-agent" },
      "step_count": 4,
      "timing": {
        "wall_ms": 3400,
        "total_tokens": 418,
        "cost_estimate_usd": 0.0041
      },
      "status": "complete"
    }
  ],
  "meta": { "total": 24, "offset": 0, "limit": 3 }
}
```

---

### GET /api/runs/:id

Returns the full run record for a single run. The `:id` can be the full 64-character SHA-256 hex string or any prefix of 7 or more characters.

**Path Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `id` | `string` | Yes | — | Full run ID or prefix (minimum 7 characters). |

**Response Schema:**

`data` is a complete Run object. See the [Data Model reference](data-model.md) for the full field list. Key fields:

| Field | Type | Description |
|-------|------|-------------|
| `id` | `string` | Full SHA-256 hex ID. |
| `created_at` | `string` | ISO 8601 creation timestamp. |
| `inputs` | `object` | Inputs passed to this run. |
| `config` | `object` | `{ "name": string, "preset"?: string }`. |
| `steps` | `string[]` | Ordered array of step IDs. |
| `branch` | `string` | Branch name. |
| `tags` | `string[]` | Tags attached to this run. |
| `status` | `string` | `"complete"` or `"failed"`. |
| `timing` | `object` | `{ "wall_ms", "prompt_tokens", "completion_tokens", "total_tokens", "cost_estimate_usd" }`. |

**curl Example:**

```bash
curl -s "http://localhost:7700/api/runs/abc1234f" | jq .
```

```json
{
  "data": {
    "id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
    "created_at": "2024-01-15T10:30:00Z",
    "inputs": { "query": "Summarize the Q3 earnings report" },
    "config": { "name": "my-agent" },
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
      "step1111...": "hash1aaa",
      "step2222...": "hash2bbb",
      "step3333...": "hash3ccc"
    },
    "provider_fingerprint": "",
    "parameter_config": {},
    "tool_schema_hash": "",
    "capability_scope": []
  }
}
```

---

### GET /api/runs/:id/steps

Returns all steps for a run, in execution order.

**Path Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `id` | `string` | Yes | — | Run ID or prefix (minimum 7 characters). |

**Response Schema:**

`data` is an array of Step objects. Each step has a `step_type` field (`"model_call"`, `"tool_call"`, or `"computation"`) and a corresponding type-specific sub-object. See the [Data Model reference](data-model.md) for complete field definitions.

**curl Example:**

```bash
curl -s "http://localhost:7700/api/runs/abc1234f/steps" | jq .
```

```json
{
  "data": [
    {
      "id": "step1111step1111step1111step1111step1111step1111step1111step1111",
      "name": "model_call:fast",
      "step_type": "model_call",
      "started_at": "2024-01-15T10:30:00Z",
      "ended_at": "2024-01-15T10:30:00.600Z",
      "children": [],
      "content_hash": "contenthash1aaa",
      "model_call": {
        "preset": "fast",
        "request_hash": "reqhash111",
        "response_hash": "reshash111",
        "provider": "openai",
        "model_id": "gpt-4o-mini",
        "fingerprint": "",
        "usage": { "prompt_tokens": 85, "completion_tokens": 42, "total_tokens": 127 }
      },
      "tool_call": null,
      "computation": null
    },
    {
      "id": "step2222step2222step2222step2222step2222step2222step2222step2222",
      "name": "tool_call:web_search",
      "step_type": "tool_call",
      "started_at": "2024-01-15T10:30:00.700Z",
      "ended_at": "2024-01-15T10:30:01.000Z",
      "children": [],
      "content_hash": "contenthash2bbb",
      "model_call": null,
      "tool_call": {
        "name": "web_search",
        "request_hash": "reqhash222",
        "response_hash": "reshash222",
        "duration_ms": 300
      },
      "computation": null
    },
    {
      "id": "step3333step3333step3333step3333step3333step3333step3333step3333",
      "name": "model_call:accurate",
      "step_type": "model_call",
      "started_at": "2024-01-15T10:30:01.100Z",
      "ended_at": "2024-01-15T10:30:02.100Z",
      "children": [],
      "content_hash": "contenthash3ccc",
      "model_call": {
        "preset": "accurate",
        "request_hash": "reqhash333",
        "response_hash": "reshash333",
        "provider": "openai",
        "model_id": "gpt-4o",
        "fingerprint": "",
        "usage": { "prompt_tokens": 65, "completion_tokens": 43, "total_tokens": 108 }
      },
      "tool_call": null,
      "computation": null
    }
  ]
}
```

---

### GET /api/runs/:id/steps/:step_id

Returns a single step by its ID.

**Path Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `id` | `string` | Yes | — | Run ID or prefix. |
| `step_id` | `string` | Yes | — | Step ID or prefix (minimum 7 characters). |

**curl Example:**

```bash
curl -s "http://localhost:7700/api/runs/abc1234f/steps/step1111" | jq .
```

```json
{
  "data": {
    "id": "step1111step1111step1111step1111step1111step1111step1111step1111",
    "name": "model_call:fast",
    "step_type": "model_call",
    "started_at": "2024-01-15T10:30:00Z",
    "ended_at": "2024-01-15T10:30:00.600Z",
    "children": [],
    "content_hash": "contenthash1aaa",
    "model_call": {
      "preset": "fast",
      "request_hash": "reqhash111",
      "response_hash": "reshash111",
      "provider": "openai",
      "model_id": "gpt-4o-mini",
      "fingerprint": "",
      "usage": { "prompt_tokens": 85, "completion_tokens": 42, "total_tokens": 127 }
    },
    "tool_call": null,
    "computation": null
  }
}
```

---

### GET /api/diff

Computes and returns a structured diff between two runs.

**Query Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `a` | `string` | Yes | — | Baseline run ID or prefix. |
| `b` | `string` | Yes | — | Candidate run ID or prefix. |

**Response Schema:**

`data` is a `RunDiff` object:

| Field | Type | Description |
|-------|------|-------------|
| `run_a` | `string` | Full ID of the baseline run. |
| `run_b` | `string` | Full ID of the candidate run. |
| `inputs_changed` | `boolean` | Whether the inputs differed. |
| `config_changed` | `boolean` | Whether the config differed. |
| `step_count_a` | `integer` | Number of steps in run A. |
| `step_count_b` | `integer` | Number of steps in run B. |
| `steps` | `StepDiff[]` | Per-step comparison. Each entry has `index`, `name`, `status` (`"unchanged"`, `"changed"`, `"added"`, `"removed"`), and `content_hash_a`/`content_hash_b`. |
| `token_delta` | `object` | `{ "prompt": N, "completion": N, "total": N }` — difference (b minus a). |
| `cost_delta_usd` | `number` | Cost difference (b minus a) in USD. |

**curl Example:**

```bash
curl -s "http://localhost:7700/api/diff?a=abc1234f&b=def5678a" | jq .
```

```json
{
  "data": {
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
        "content_hash_a": "contenthash1aaa",
        "content_hash_b": "contenthash1zzz"
      },
      {
        "index": 1,
        "name": "tool_call:web_search",
        "status": "unchanged",
        "content_hash_a": "contenthash2bbb",
        "content_hash_b": "contenthash2bbb"
      },
      {
        "index": 2,
        "name": "model_call:accurate",
        "status": "removed",
        "content_hash_a": "contenthash3ccc",
        "content_hash_b": null
      }
    ],
    "token_delta": { "prompt": -58, "completion": -44, "total": -102 },
    "cost_delta_usd": -0.0014
  }
}
```

---

### GET /api/branches

Returns all branches and the run ID each currently points to.

**Query Parameters:** None.

**curl Example:**

```bash
curl -s "http://localhost:7700/api/branches" | jq .
```

```json
{
  "data": [
    {
      "name": "main",
      "run_id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
      "updated_at": "2024-01-15T10:30:00Z"
    },
    {
      "name": "staging",
      "run_id": "ghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012b",
      "updated_at": "2024-01-15T07:00:00Z"
    }
  ]
}
```

---

### GET /api/tags

Returns all tags in the project and the run IDs they label.

**Query Parameters:** None.

**curl Example:**

```bash
curl -s "http://localhost:7700/api/tags" | jq .
```

```json
{
  "data": [
    {
      "tag": "eval-passed",
      "run_ids": [
        "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f"
      ]
    },
    {
      "tag": "production",
      "run_ids": [
        "ghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012b"
      ]
    },
    {
      "tag": "v1.0.0",
      "run_ids": [
        "mno7890dmno7890dmno7890dmno7890dmno7890dmno7890dmno7890dmno7890d"
      ]
    }
  ]
}
```

---

### GET /api/promotions

Returns the history of all promotions — records of which runs were promoted to which stages and when.

**Query Parameters:** None.

**curl Example:**

```bash
curl -s "http://localhost:7700/api/promotions" | jq .
```

```json
{
  "data": [
    {
      "run_id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
      "stage": "production",
      "promoted_at": "2024-01-15T10:35:00Z"
    },
    {
      "run_id": "ghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012bghi9012b",
      "stage": "staging",
      "promoted_at": "2024-01-15T07:05:00Z"
    }
  ]
}
```

---

### GET /api/evals/:run_id

Returns the evaluation report for a run, if one has been generated.

**Path Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `run_id` | `string` | Yes | — | Run ID or prefix. |

**Response Schema:**

`data` is an `EvalReport` object:

| Field | Type | Description |
|-------|------|-------------|
| `run_id` | `string` | Full run ID. |
| `passed` | `boolean` | Whether all eval checks passed. |
| `score` | `number` | Aggregate score from 0.0 to 1.0, if applicable. `null` if no scoring eval was run. |
| `checks` | `EvalCheck[]` | Individual check results. Each has `name`, `passed`, `message`. |
| `evaluated_at` | `string` | ISO 8601 timestamp of when the eval ran. |

**curl Example:**

```bash
curl -s "http://localhost:7700/api/evals/abc1234f" | jq .
```

```json
{
  "data": {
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
      }
    ],
    "evaluated_at": "2024-01-15T10:30:05Z"
  }
}
```

---

### GET /api/stats

Returns aggregate statistics for the project: total runs, total tokens, total estimated cost, and per-branch run counts.

**Query Parameters:** None.

**curl Example:**

```bash
curl -s "http://localhost:7700/api/stats" | jq .
```

```json
{
  "data": {
    "total_runs": 24,
    "total_steps": 87,
    "total_tokens": 12450,
    "total_cost_usd": 0.0842,
    "runs_by_branch": {
      "main": 18,
      "staging": 4,
      "feature": 2
    },
    "runs_by_status": {
      "complete": 23,
      "failed": 1
    }
  }
}
```

---

### POST /api/replay

Triggers a replay of a captured run. Returns the new run ID created by the replay.

**Request Body:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `run_id` | `string` | Yes | — | ID (or prefix) of the run to replay. |
| `mode` | `string` | Yes | — | Replay mode: `"frozen"` (serve stored outputs), `"live"` (re-execute against APIs), or `"hybrid"` (stored tool outputs, live model calls). |

**Response Schema:**

`data` contains:

| Field | Type | Description |
|-------|------|-------------|
| `new_run_id` | `string` | Full ID of the newly created run. |
| `parent_run_id` | `string` | Full ID of the source run that was replayed. |
| `mode` | `string` | The replay mode that was used. |

**curl Example:**

```bash
curl -s -X POST http://localhost:7700/api/replay \
  -H "Content-Type: application/json" \
  -d '{"run_id": "abc1234f", "mode": "frozen"}' | jq .
```

```json
{
  "data": {
    "new_run_id": "xyz9999axyz9999axyz9999axyz9999axyz9999axyz9999axyz9999axyz9999a",
    "parent_run_id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
    "mode": "frozen"
  }
}
```

---

### POST /api/promote

Promotes a run to a named deployment stage. Creates a promotion record and attaches the stage name as a tag.

**Request Body:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| `run_id` | `string` | Yes | — | ID (or prefix) of the run to promote. |
| `stage` | `string` | Yes | — | Stage name, e.g. `"staging"`, `"production"`, `"canary"`. |

**Response Schema:**

`data` contains:

| Field | Type | Description |
|-------|------|-------------|
| `run_id` | `string` | Full ID of the promoted run. |
| `stage` | `string` | Stage the run was promoted to. |
| `promoted_at` | `string` | ISO 8601 timestamp of the promotion. |

**curl Example:**

```bash
curl -s -X POST http://localhost:7700/api/promote \
  -H "Content-Type: application/json" \
  -d '{"run_id": "abc1234f", "stage": "production"}' | jq .
```

```json
{
  "data": {
    "run_id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
    "stage": "production",
    "promoted_at": "2024-01-15T10:35:00Z"
  }
}
```
