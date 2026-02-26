# Core Concepts

> This page defines all ten core Pearity concepts — Run, Step, Content Hash, Branch, Tag, Model Preset, Diff, Replay, Eval, and Promotion — with definitions, analogies, and concrete CLI or code examples.

<!-- LLM-IMPORTANT: Read this page before attempting to write Pearity integration code. These concepts map directly to SDK functions and CLI commands. -->

## Relationship Diagram

The diagram below shows how all concepts relate to each other. Refer back to it as you read each section.

```
Branch ("main") ──points to──→ Run (abc1234)
                                  │
                                  ├── Step: model_call ("generate")
                                  ├── Step: tool_call ("search")
                                  └── Step: model_call ("refine")

Tag ("v1.0") ──points to──→ Run (abc1234)
Promotion ("production") ──points to──→ Run (def5678)

Diff: Run(abc1234) ←──compared──→ Run(def5678)
Replay: Run(abc1234) ──re-executed──→ Run(ghi9012)  [parent: abc1234]
Eval: Run(abc1234) ──evaluated──→ EvalReport { passed: true, score: 0.92 }
```

---

## 1. Run

A Run is the atomic unit of Pearity — the complete record of one execution of your AI system, from inputs to final output. It captures the configuration used, every step taken, all costs incurred, and metadata like branch and tags. The analogy is a Git commit: just as a commit captures a snapshot of source code at a point in time, a Run captures a snapshot of an AI execution.

Every Run is identified by a content hash (see [Content Hash](#3-content-hash)) so that two identical executions always produce the same Run ID. Timestamps are recorded but do not affect the ID.

```bash
pearity show abc1234f
```

```
run abc1234f
  branch:  main
  inputs:  {"query": "Summarize recent news about renewable energy"}
  config:  {"name": "my-agent"}
  tags:    [v1.0]
  steps:   3
  cost:    $0.000016
  created: 2024-11-15T14:23:01Z
```

---

## 2. Step

A Step is a single node in the execution tree within a Run. Every meaningful operation your AI system performs is recorded as a Step. There are three Step types:

- **model_call** — a call to a language model (prompt in, completion out)
- **tool_call** — a call to an external tool or function (request in, response out)
- **computation** — any other processing, transformation, or scoring operation

The analogy is a function call in a stack trace: just as a stack trace records the sequence of function calls that led to a result, the Step tree records the sequence of AI operations that produced the Run's output.

```bash
pearity show abc1234f --steps
```

```
run abc1234f
  steps:
    ├── model_call  "fast"          gpt-4o-mini   28+24 tok  $0.000016
    ├── tool_call   "web_search"                  312ms
    └── computation "format-results"
```

In Python, Steps are recorded using `run.record_model_call()`, `run.record_tool_call()`, and `run.record_computation()`:

```python
import pearity

with pearity.run_context(
    inputs={"query": "What is the boiling point of water?"},
    config={"name": "science-agent"},
) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "What is the boiling point of water?"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "100°C at sea level."}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=12,
        completion_tokens=8,
        cost_usd=0.000006,
    )
```

---

## 3. Content Hash

Every Run and Step is identified by the SHA-256 hash of its content. The content hash is computed from the inputs, configuration, and ordered step content hashes. Timestamps are intentionally excluded so that two identical executions produce the same Run ID regardless of when they run.

The analogy is Git's content-addressed object store: just as `git hash-object` produces the same SHA-1 for identical file contents, Pearity produces the same Run ID for identical executions.

Large payloads (over 4096 bytes) are stored as separate gzip-compressed objects under `.pearity/objects/<2-char-prefix>/<sha256>.gz`. Step records store only the hash reference, keeping the index compact.

The `.pearity/` directory structure:

```
.pearity/
├── config.toml
├── objects/<2-char-prefix>/<sha256>.gz   # gzip-compressed blobs >4KB
├── runs/<run-id>.json                     # run manifests
├── runs/<step-id>.step.json               # step records
├── index/runs.idx                         # newline-delimited JSON index
└── refs/
    ├── heads/<branch-name>                # plain text: run ID
    ├── tags/<tag-name>                    # plain text: run ID
    └── promotions/<stage-name>            # plain text: run ID
```

---

## 4. Branch

A Branch is a named pointer to a Run, just like a Git branch points to a commit. When you capture a new run on a branch, the branch pointer advances to the new Run ID. The default branch is `main`, auto-detected from your git repository if present.

Branches let you track different lines of development — for example, `main` for your current agent, `experiment/claude-switch` for a variant that uses a different model.

```bash
# List all branches
pearity branch --list
```

```
* main        abc1234f
  experiment  def5678a
```

```bash
# Create a new branch
pearity branch --create experiment/claude-switch

# View runs on a specific branch
pearity log --branch experiment/claude-switch
```

---

## 5. Tag

A Tag is an immutable label attached to a specific Run. Unlike a branch, a tag does not move when new runs are captured. Tags are used to mark significant runs — for example, the run that was evaluated before a production deployment, or the run that represents a known-good baseline.

The analogy is a Git tag: it permanently marks a point in history.

```bash
# Tag a run from the CLI
pearity tag abc1234f v1.0-baseline
```

```python
# Tag a run from the Python SDK
import pearity

with pearity.run_context(inputs={"query": "test query"}, config={"name": "my-agent"}) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "test query"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "test response"}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=5,
        completion_tokens=3,
        cost_usd=0.000003,
    )
    run.add_tag("v1.0-baseline")
```

Filter the log by tag:

```bash
pearity log --tag v1.0-baseline
```

---

## 6. Model Preset

A Model Preset is a named configuration that maps to a specific provider, model, and parameters. User code references presets by name (for example, `"fast"` or `"quality"`), never by vendor or model ID directly. This means you can switch from GPT-4o-mini to Claude Haiku by changing one line in `config.toml`, without touching any application code.

Presets are defined in `.pearity/config.toml`:

```toml
[presets.fast]
provider = "openai"
model_id = "gpt-4o-mini"
temperature = 0.3
max_tokens = 1000

[presets.quality]
provider = "openai"
model_id = "gpt-4o"
temperature = 0.1
max_tokens = 4000
```

In application code, pass the preset name to `record_model_call`:

```python
import pearity

with pearity.run_context(inputs={"query": "hello"}, config={"name": "my-agent"}) as run:
    # Uses the "fast" preset defined in config.toml
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "hello"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "Hello!"}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=4,
        completion_tokens=2,
        cost_usd=0.000002,
    )
```

---

## 7. Diff

A Diff is a structural comparison of two Runs. It shows what changed between them: input differences, configuration differences, and step-by-step output differences. This is how you answer "why did the output change when I switched models?" or "what did the last deployment change?"

The analogy is `git diff`, but for execution traces instead of source code.

```bash
pearity diff abc1234f def5678a
```

```
diff abc1234f → def5678a

  inputs:
    query:  "Summarize recent news" → "Summarize recent news" (unchanged)

  config:
    name:   "my-agent" → "my-agent" (unchanged)

  steps:
    [0] model_call "fast"
        model_id:           gpt-4o-mini → claude-haiku-3
        prompt_tokens:      28 → 31
        completion_tokens:  24 → 19
        cost_usd:           0.000016 → 0.000009
        response.content:   "Renewable energy capacity reached..."
                          → "Solar and wind power saw record installations..."

    [1] tool_call "web_search"
        duration_ms:        312.0 → 287.0 (unchanged structure)

    [2] computation "format-results"
        output:             "- Solar capacity doubles\n- Wind investment up 30%"
                          → "- Record solar installations\n- Wind surges 30%"
```

---

## 8. Replay

Replay re-executes a Run. There are three replay modes:

- **frozen** — use the stored outputs from the original run (deterministic, no API calls)
- **live** — make real API calls and capture a new run (non-deterministic, tests live behavior)
- **hybrid** — use stored outputs for some steps and live calls for others (selective testing)

The replay produces a new Run with a `parent` field pointing to the original. This lets you trace a lineage of reruns back to the original execution.

```bash
# Replay using stored outputs (no API calls required)
pearity replay abc1234f --mode frozen

# Replay with real API calls
pearity replay abc1234f --mode live
```

```
Replaying run abc1234f (mode: live)...
New run captured: ghi9012b (parent: abc1234f)
  3 steps  $0.000014  0.8s
```

After a live replay, diff the original and the new run to see what changed:

```bash
pearity diff abc1234f ghi9012b
```

---

## 9. Eval

An Eval is a test that checks properties of a Run or compares two Runs. There are three eval types:

- **assertion** — a boolean check on a single run (for example, "response length is under 500 characters")
- **comparison** — a boolean check comparing two runs (for example, "new run has lower cost than baseline")
- **scoring** — a numeric score assigned to a run (for example, a relevance score from 0.0 to 1.0)

Evals are the foundation of Pearity's promotion system. A run can be promoted to a stage only if its evals pass.

```bash
# Export a run for external eval processing
pearity export abc1234f --output run-abc1234f.json
```

Evals are defined and run programmatically using the SDK. An eval that checks response cost:

```python
import pearity
import json

with open("run-abc1234f.json") as f:
    run_data = json.load(f)

total_cost = sum(
    step.get("cost_usd", 0.0)
    for step in run_data["steps"]
    if step["type"] == "model_call"
)

passed = total_cost < 0.01
score = max(0.0, 1.0 - (total_cost / 0.01))

print(f"Cost eval: passed={passed}, score={score:.3f}, cost=${total_cost:.6f}")
```

---

## 10. Promotion

Promotion moves a Run to a named deployment stage, such as `staging` or `production`. A promotion is a named pointer in `.pearity/refs/promotions/<stage-name>` that records which Run ID is currently active in that stage.

Promotion is the mechanism that connects Pearity to your deployment workflow. Before promoting a Run to production, you run evals to verify it meets your quality and cost thresholds. If the evals pass, you promote. If not, you investigate using diff and replay.

```bash
# Promote a run to staging
pearity promote abc1234f staging
```

```
Promoted abc1234f to staging
```

```bash
# Promote to production
pearity promote abc1234f production
```

```
Promoted abc1234f to production
```

The promotion record is stored at `.pearity/refs/promotions/production` and contains the run ID as plain text. This makes it easy to integrate with CI/CD scripts that need to know which run is deployed.
