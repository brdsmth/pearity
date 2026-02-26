# Pearity

Version control for AI execution traces. Captures every LLM/agent run as an immutable, content-addressed artifact that can be replayed, diffed, evaluated, promoted, and branched.

**Analogy:** Git is to source code as Pearity is to AI execution traces.

---

## Install

```bash
# Python SDK
pip install "pearity>=0.1,<1.0"

# TypeScript SDK
npm install pearity

# CLI (standalone)
cargo install pearity-cli
```

---

## Quick Start

**1. Initialize a project**

```bash
cd my-agent-project
pearity init
```

**2. Capture a run (Python)**

```python
import pearity

with pearity.run_context(inputs={"query": "summarize this document"}) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "summarize this document"}]},
        response={"choices": [{"message": {"content": "Here is the summary..."}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=120,
        completion_tokens=80,
        cost_usd=0.00003,
    )
```

**3. Inspect runs**

```bash
pearity log
# abc1234f  main  2m ago   gpt-4o-mini  3 steps  $0.00003

pearity show abc1234f --steps
# ▼ run abc1234f
#   └── model_call: "record_model_call" [gpt-4o-mini] (0.3s)

pearity diff abc1234f def5678a
# Diff Summary
#   abc1234f → def5678a
#   Steps: +0 -0 ~1 =0
```

**4. Open the web UI**

```bash
pearity ui
# Pearity UI running at http://localhost:7700
```

---

## Key Concepts

| Concept | Description |
|---------|-------------|
| **Run** | Atomic unit of capture. Identified by SHA-256 hash of its content. |
| **Step** | A node within a run: `model_call`, `tool_call`, or `computation`. |
| **Branch** | Named pointer to a run. Auto-detected from git if not specified. |
| **Tag** | Immutable label on a run (`pearity tag <id> v1.0`). |
| **Diff** | Structural comparison of two runs: inputs, config, step-by-step outputs. |
| **Replay** | Re-execute a run. Modes: `frozen` (stored outputs), `live` (real API), `hybrid`. |
| **Eval** | Test that checks properties of a run or compares two runs. |
| **Promotion** | Advance a run to a named stage (`staging`, `production`) as a deployment gate. |

---

## TypeScript

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "summarize this document" },
  config: { name: "my-agent" },
});

ctx.recordModelCall({
  preset: "fast",
  request: { messages: [{ role: "user", content: "summarize this document" }] },
  response: { choices: [{ message: { content: "Here is the summary..." } }] },
  provider: "openai",
  modelId: "gpt-4o-mini",
  promptTokens: 120,
  completionTokens: 80,
  costUsd: 0.00003,
});

await ctx.finalize();
```

---

## Storage Layout

```
.pearity/
├── config.toml                          # Project configuration
├── objects/<2-char-prefix>/<sha256>.gz  # Content-addressed blobs
├── runs/<run-id>.json                   # Run manifests
├── runs/<step-id>.step.json             # Step records
├── index/runs.idx                       # Newline-delimited JSON index
└── refs/
    ├── heads/<branch-name>              # Branch pointers
    ├── tags/<tag-name>                  # Tag pointers
    └── promotions/<stage-name>          # Promotion stage pointers
```

---

## CLI Reference

```bash
pearity init                             # Initialize .pearity/
pearity log [--branch <b>] [--tag <t>]  # List runs
pearity show <id> [--steps]             # Inspect a run
pearity diff <id-a> <id-b>              # Compare two runs
pearity replay <id> [--frozen|--live]   # Re-execute a run
pearity eval <id> [--suite <name>]      # Run evals
pearity branch create <name> <id>       # Create a branch
pearity promote <id> <stage>            # Promote to staging/production
pearity tag <id> <name>                 # Tag a run
pearity export <id> [--format json|md]  # Export a run
pearity ui [--port 7700] [--no-open]    # Launch web UI
```

---

## Docs

See `docs/` for the full documentation site (built with mdBook).

```bash
mdbook serve docs/     # Serves at http://localhost:3000
```

LLM-optimized entry points: `docs/llms.txt` (concise) and `docs/llms-full.txt` (complete, ~80k tokens).
