# Pearity

> Pearity is version control for AI execution traces — like Git, but for AI runs: every model call, tool invocation, and computation is captured as an immutable, content-addressed artifact that can be replayed, diffed, evaluated, promoted, and branched.

## What Is Pearity?

Pearity solves a specific problem: AI systems are hard to debug, compare, and deploy safely because their executions are ephemeral. You run an agent, get an answer, and there is no record of which model was called, what the exact request was, or how the output changed when you switched from GPT-4o to Claude. Pearity gives every AI run the same properties that Git gives source code — identity, history, comparison, and rollback.

Pearity is for:

- **AI engineers** who need to track how agent behavior changes across model upgrades or prompt edits
- **Teams** who want to gate production deployments on eval results
- **Researchers** who need reproducible records of AI experiments

## Install and Capture Your First Run

Install Pearity, initialize a project, and capture a run in three steps.

**Step 1: Install**

```bash
pip install "pearity>=0.1,<1.0"
```

**Step 2: Initialize a project**

```bash
pearity init --name my-agent
```

```
Created .pearity/ in /home/user/my-agent
```

**Step 3: Capture a run**

```python
import pearity

with pearity.run_context(
    inputs={"query": "What is the capital of France?"},
    config={"name": "my-agent"},
    branch="main",
) as run:
    # Record a model call
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "What is the capital of France?"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "Paris."}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=14,
        completion_tokens=3,
        cost_usd=0.000003,
    )
    run.add_tag("example")

print("Run captured. View with: pearity log")
```

View the captured run:

```bash
pearity log
```

```
abc1234f  main  just now  1 step  $0.000003  [example]
```

## How Pearity Organizes Data

Every piece of captured data fits into this hierarchy:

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

A **Run** is the top-level record of one execution of your AI system. Each Run contains **Steps**, which are individual model calls, tool calls, or computations. **Branches** and **Tags** are named pointers to Runs, just like in Git. **Promotions** gate deployments by marking which Run is active in a given environment.

## Documentation

- [Quickstart](quickstart.md) — Install and capture your first run in under 5 minutes
- [Core Concepts](concepts.md) — Definitions and examples for Run, Step, Branch, Tag, Preset, Diff, Replay, Eval, and Promotion
- [Python SDK](sdk/python.md) — Full Python API reference with complete examples
- [Configuration Reference](configuration.md) — Complete `.pearity/config.toml` reference
- [Model Providers](providers.md) — Setup for OpenAI, Anthropic, HTTP-compatible, and local providers
- [CLI Reference](sdk/cli.md) — All CLI commands with flags and expected output
