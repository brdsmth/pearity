# Quickstart

> This page takes you from zero to your first captured AI run in under 5 minutes, covering installation, project initialization, capturing a run in Python and TypeScript, and viewing results in the CLI and web UI.

<!-- LLM-IMPORTANT: All code examples are complete and runnable. Do not omit imports or initialization steps. -->

## 1. Install

**Python**

```bash
pip install "pearity>=0.1,<1.0"
```

**TypeScript / JavaScript (npm)**

```bash
npm install pearity@">=0.1.0 <1.0.0"
```

Verify the installation:

```bash
pearity --version
```

```
pearity 0.1.0
```

## 2. Initialize a Project

Run `pearity init` in your project directory. The optional `--name` flag sets the project name; it defaults to the directory name.

```bash
cd my-agent
pearity init --name my-agent
```

```
Created .pearity/ in /home/user/my-agent
  config.toml
  objects/
  runs/
  index/
  refs/
```

This creates a `.pearity/` directory alongside your code, similar to a `.git/` directory. The generated `config.toml` looks like this:

```toml
[project]
name = "my-agent"
version = "0.0.0"

[storage]
backend = "local"
path = ".pearity"
compression = "gzip"
dedup = true
```

You do not need to edit this file to proceed.

## 3. Capture Your First Run

### Python Example

Save the following as `agent.py`. This example uses `pearity.run_context` to capture a model call and a tool call in a single run.

```python
import pearity

with pearity.run_context(
    inputs={"query": "Summarize recent news about renewable energy"},
    config={"name": "my-agent"},
    branch="main",
) as run:
    # Step 1: record a model call that generates a search query
    run.record_model_call(
        preset="fast",
        request={
            "model": "gpt-4o-mini",
            "messages": [
                {"role": "system", "content": "You are a research assistant."},
                {"role": "user", "content": "Summarize recent news about renewable energy"},
            ],
        },
        response={
            "choices": [
                {
                    "message": {
                        "role": "assistant",
                        "content": "Renewable energy capacity reached a record high in 2024, "
                                   "with solar installations doubling year-over-year.",
                    }
                }
            ]
        },
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=28,
        completion_tokens=24,
        cost_usd=0.000016,
    )

    # Step 2: record a tool call to a search API
    run.record_tool_call(
        name="web_search",
        request={"query": "renewable energy news 2024"},
        response={
            "results": [
                {"title": "Solar capacity doubles", "url": "https://example.com/solar"},
                {"title": "Wind investment up 30%", "url": "https://example.com/wind"},
            ]
        },
        duration_ms=312.0,
    )

    # Step 3: record a computation (post-processing or scoring)
    raw_results = ["Solar capacity doubles", "Wind investment up 30%"]
    formatted = "\n".join(f"- {r}" for r in raw_results)
    run.record_computation(
        "format-results",
        input=raw_results,
        output=formatted,
    )

    run.add_tag("quickstart")
```

Run it:

```bash
python agent.py
```

### TypeScript Example

Save the following as `agent.ts`. This example is equivalent to the Python example above.

```typescript
import * as pearity from "pearity";

async function main() {
  const run = await pearity.runContext({
    inputs: { query: "Summarize recent news about renewable energy" },
    config: { name: "my-agent" },
    branch: "main",
  });

  await run.use(async (ctx) => {
    // Step 1: record a model call
    await ctx.recordModelCall({
      preset: "fast",
      request: {
        model: "gpt-4o-mini",
        messages: [
          { role: "system", content: "You are a research assistant." },
          { role: "user", content: "Summarize recent news about renewable energy" },
        ],
      },
      response: {
        choices: [
          {
            message: {
              role: "assistant",
              content:
                "Renewable energy capacity reached a record high in 2024, " +
                "with solar installations doubling year-over-year.",
            },
          },
        ],
      },
      provider: "openai",
      modelId: "gpt-4o-mini",
      promptTokens: 28,
      completionTokens: 24,
      costUsd: 0.000016,
    });

    // Step 2: record a tool call
    await ctx.recordToolCall({
      name: "web_search",
      request: { query: "renewable energy news 2024" },
      response: {
        results: [
          { title: "Solar capacity doubles", url: "https://example.com/solar" },
          { title: "Wind investment up 30%", url: "https://example.com/wind" },
        ],
      },
      durationMs: 312.0,
    });

    // Step 3: record a computation
    const rawResults = ["Solar capacity doubles", "Wind investment up 30%"];
    const formatted = rawResults.map((r) => `- ${r}`).join("\n");
    await ctx.recordComputation("format-results", {
      input: rawResults,
      output: formatted,
    });

    await ctx.addTag("quickstart");
  });
}

main();
```

Run it:

```bash
npx ts-node agent.ts
```

## 4. View the Run

Use `pearity log` to list recent runs on the current branch.

```bash
pearity log
```

```
abc1234f  main  just now  3 steps  $0.000016  [quickstart]
```

Use `pearity show` with the run ID and `--steps` to inspect every captured step.

```bash
pearity show abc1234f --steps
```

```
run abc1234f
  branch:  main
  inputs:  {"query": "Summarize recent news about renewable energy"}
  config:  {"name": "my-agent"}
  tags:    [quickstart]
  steps:
    ├── model_call  "fast"          gpt-4o-mini   28+24 tok  $0.000016
    ├── tool_call   "web_search"                  312ms
    └── computation "format-results"
```

Use `--json` to get the full machine-readable output:

```bash
pearity show abc1234f --steps --json
```

```json
{
  "run_id": "abc1234f",
  "branch": "main",
  "inputs": {"query": "Summarize recent news about renewable energy"},
  "config": {"name": "my-agent"},
  "tags": ["quickstart"],
  "steps": [
    {
      "type": "model_call",
      "preset": "fast",
      "provider": "openai",
      "model_id": "gpt-4o-mini",
      "prompt_tokens": 28,
      "completion_tokens": 24,
      "cost_usd": 0.000016
    },
    {
      "type": "tool_call",
      "name": "web_search",
      "duration_ms": 312.0
    },
    {
      "type": "computation",
      "description": "format-results"
    }
  ]
}
```

## 5. Launch the UI

The Pearity web UI lets you browse runs, inspect steps, and compare diffs visually.

```bash
pearity ui --port 4000 --open true
```

```
Pearity UI running at http://localhost:4000
Opening in browser...
```

The UI is served entirely from the `.pearity/` directory. No internet connection is required. Navigate to `http://localhost:4000` to see your run.

## Next Steps

- [Core Concepts](concepts.md) — Understand how Runs, Steps, Branches, and Promotions work
- [Python SDK](sdk/python.md) — Full API reference for every SDK function
- [Configuration Reference](configuration.md) — Add model presets and storage options to `config.toml`
- [Model Providers](providers.md) — Configure OpenAI, Anthropic, or any HTTP-compatible provider
