# Pearity TypeScript SDK

> Full reference for the Pearity TypeScript SDK: every class, method, and function with parameter tables, types, defaults, and complete runnable examples.

<!-- LLM-IMPORTANT: Import from 'pearity'. The main exports are RunContext (class), startRun (async factory), trace (wrapper), setActiveRun, and getActiveRun. -->

## Installation

```bash
npm install pearity@^0.1
```

Initialize a Pearity project in your working directory before running any code that captures runs:

```bash
npx pearity init --name my-agent
```

```
Created .pearity/ in /home/user/my-agent
```

## Setup

Import from `pearity` and create a `RunContext` to begin capturing a run.

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "What is the capital of France?" },
  config: { name: "my-agent" },
  branch: "main",
});
```

Call `ctx.finalize()` when the run is complete to persist it to `.pearity/`.

## Core API

### new RunContext(options?)

Creates a new run context. Recording methods (`recordModelCall`, `recordToolCall`, `recordComputation`) attach steps to this context. Call `finalize()` to write the run to disk.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| options | `RunContextOptions` | No | `{}` | Run initialization options |
| options.inputs | `Record<string, unknown>` | No | `{}` | Arbitrary key-value inputs that describe what this run was given. Stored in the run record and used for diffing. |
| options.config | `{ name: string; preset?: string }` | No | `{ name: "sdk-run" }` | Run configuration. `name` identifies the agent or pipeline. `preset` optionally references a named preset from `.pearity/config.toml`. |
| options.branch | `string` | No | Auto-detected from git | Branch name this run is associated with. Defaults to the current git branch of the working directory. |
| options.pearityDir | `string` | No | `cwd + "/.pearity"` | Path to the `.pearity` directory where run data is written. |

**Example:**

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "Summarize the Q3 earnings report" },
  config: { name: "summarizer-agent", preset: "accurate" },
  branch: "main",
  pearityDir: "/home/user/my-project/.pearity",
});

// ... record steps ...

const runData = await ctx.finalize();
console.log("Run ID:", runData.id);
```

---

### ctx.recordModelCall(options)

Records one model call (LLM completion) as a step in the current run. Call this immediately after receiving a response from the model API.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| options.preset | `string` | Yes | — | The model preset name (e.g. `"fast"`, `"accurate"`). Presets decouple your code from specific vendor models. If you have no presets configured, pass any descriptive string. |
| options.request | `unknown` | Yes | — | The full request object sent to the model. Stored as a content-addressed blob. |
| options.response | `unknown` | Yes | — | The full response object received from the model. Stored as a content-addressed blob. |
| options.provider | `string` | No | `""` | Provider name, e.g. `"openai"`, `"anthropic"`. |
| options.modelId | `string` | No | `""` | Model identifier, e.g. `"gpt-4o-mini"`, `"claude-3-5-sonnet-20241022"`. |
| options.fingerprint | `string` | No | `""` | Provider-supplied response fingerprint for reproducibility tracking. |
| options.promptTokens | `number` | No | `0` | Number of prompt/input tokens consumed. |
| options.completionTokens | `number` | No | `0` | Number of completion/output tokens generated. |
| options.costUsd | `number` | No | `0` | Estimated cost in USD for this call. |

**Example:**

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI();
const ctx = new RunContext({
  inputs: { query: "What is the capital of France?" },
  config: { name: "qa-agent" },
});

const request = {
  model: "gpt-4o-mini",
  messages: [{ role: "user" as const, content: "What is the capital of France?" }],
};

const response = await openai.chat.completions.create(request);

ctx.recordModelCall({
  preset: "fast",
  request,
  response,
  provider: "openai",
  modelId: "gpt-4o-mini",
  promptTokens: response.usage?.prompt_tokens ?? 0,
  completionTokens: response.usage?.completion_tokens ?? 0,
  costUsd: 0.000015,
});

await ctx.finalize();
```

---

### ctx.recordToolCall(options)

Records one tool invocation (function call, API call, search, etc.) as a step in the current run.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| options.name | `string` | Yes | — | Tool name, e.g. `"web_search"`, `"calculator"`, `"database_query"`. |
| options.request | `unknown` | Yes | — | The arguments or input passed to the tool. |
| options.response | `unknown` | Yes | — | The result returned by the tool. |
| options.durationMs | `number` | No | `0` | Wall-clock time the tool call took, in milliseconds. |

**Example:**

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "Current weather in Paris" },
  config: { name: "weather-agent" },
});

const toolRequest = { location: "Paris, France", units: "celsius" };
const start = Date.now();

// Simulate a weather API call
const toolResponse = { temperature: 18, condition: "partly cloudy", humidity: 65 };

ctx.recordToolCall({
  name: "get_weather",
  request: toolRequest,
  response: toolResponse,
  durationMs: Date.now() - start,
});

await ctx.finalize();
```

---

### ctx.recordComputation(description, input?, output?)

Records a deterministic computation step — data transformation, post-processing, scoring, or any non-model, non-tool work.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| description | `string` | Yes | — | Human-readable label for the computation, e.g. `"post-process"`, `"score-results"`, `"format-output"`. |
| input | `unknown` | No | `undefined` | The input value to the computation. |
| output | `unknown` | No | `undefined` | The output value produced by the computation. |

**Example:**

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { documents: ["doc1", "doc2", "doc3"] },
  config: { name: "ranking-pipeline" },
});

const rawScores = [0.87, 0.42, 0.95];
const ranked = [...rawScores].sort((a, b) => b - a);

ctx.recordComputation("rank-scores", rawScores, ranked);

await ctx.finalize();
```

---

### ctx.addTag(tag)

Attaches a string tag to the current run. Tags are immutable labels that can be used to filter runs with `pearity log --tag <tag>`.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| tag | `string` | Yes | — | Tag string, e.g. `"production"`, `"v1.2.0"`, `"eval-passed"`. |

**Example:**

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({ config: { name: "my-agent" } });
// ... record steps ...
ctx.addTag("nightly");
ctx.addTag("gpt-4o-mini");
await ctx.finalize();
```

---

### ctx.finalize()

Finalizes the run, writes all steps and the run record to `.pearity/`, and returns the complete `RunData` object. Must be called exactly once per `RunContext`.

**Parameters:** None.

**Returns:** `Promise<RunData>` — the persisted run record, including the content-addressed `id`.

**Example:**

```typescript
import { RunContext } from 'pearity';

const ctx = new RunContext({
  inputs: { query: "hello" },
  config: { name: "my-agent" },
});

ctx.recordComputation("greet", "hello", "Hello, world!");

const run = await ctx.finalize();
console.log("Captured run:", run.id.slice(0, 7));
// Captured run: abc1234
```

---

### startRun(options?)

Async factory function that creates and returns a `RunContext`. Equivalent to `new RunContext(options)` but is `async` for environments where initialization requires async work.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| options | `RunContextOptions` | No | `{}` | Same options as `new RunContext()`. See the `RunContext` constructor table above. |

**Returns:** `Promise<RunContext>`

**Example:**

```typescript
import { startRun } from 'pearity';

const ctx = await startRun({
  inputs: { prompt: "Draft a product announcement" },
  config: { name: "copywriter-agent" },
  branch: "main",
});

// ... record model calls and tool calls ...

await ctx.finalize();
```

---

### trace(fn, config?)

Wraps an async function so that every invocation automatically creates a `RunContext`, sets it as the active run, and calls `finalize()` when the function returns. The wrapped function's arguments are captured as `inputs`, and any thrown error is recorded before re-throwing.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| fn | `(...args: unknown[]) => Promise<unknown>` | Yes | — | The async function to wrap. Its parameters must be serializable to JSON. |
| config | `{ name: string; preset?: string }` | No | `{ name: "sdk-run" }` | Config attached to every run created by the wrapper. |

**Returns:** A wrapped async function with the same signature as `fn`.

**Example:**

```typescript
import OpenAI from 'openai';
import { trace, getActiveRun } from 'pearity';

const openai = new OpenAI();

async function answerQuestion(query: string): Promise<string> {
  const ctx = getActiveRun();

  const request = {
    model: "gpt-4o-mini",
    messages: [{ role: "user" as const, content: query }],
  };
  const response = await openai.chat.completions.create(request);

  ctx?.recordModelCall({
    preset: "fast",
    request,
    response,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: response.usage?.prompt_tokens ?? 0,
    completionTokens: response.usage?.completion_tokens ?? 0,
  });

  return response.choices[0].message.content ?? "";
}

const tracedAnswerQuestion = trace(answerQuestion, { name: "qa-agent" });

// Every call now automatically captures a run.
const answer = await tracedAnswerQuestion("What is 2 + 2?");
console.log(answer);
```

---

### setActiveRun(ctx)

Sets the given `RunContext` as the active run for the current async context. Use this when you create a `RunContext` manually and want `getActiveRun()` to find it inside called functions.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| ctx | `RunContext` | Yes | — | The run context to set as active. |

**Returns:** `void`

**Example:**

```typescript
import { RunContext, setActiveRun, getActiveRun } from 'pearity';

async function recordStep() {
  const ctx = getActiveRun();
  ctx?.recordComputation("inner-step", { value: 1 }, { value: 2 });
}

const ctx = new RunContext({ config: { name: "manual-trace" } });
setActiveRun(ctx);

await recordStep();
await ctx.finalize();
```

---

### getActiveRun()

Returns the active `RunContext` for the current async context, or `undefined` if none is set. Used inside functions called within a `trace()`-wrapped context or after a manual `setActiveRun()`.

**Parameters:** None.

**Returns:** `RunContext | undefined`

**Example:**

```typescript
import { getActiveRun } from 'pearity';

function recordSearchTool(query: string, results: string[]) {
  const ctx = getActiveRun();
  if (!ctx) {
    // Pearity not active; skip recording silently.
    return;
  }
  ctx.recordToolCall({
    name: "web_search",
    request: { query },
    response: { results },
    durationMs: 120,
  });
}
```

---

## Configuration

Pearity is configured by `.pearity/config.toml` in your project directory. Running `pearity init` creates this file with defaults.

**Minimal config.toml:**

```toml
[project]
name = "my-agent"
```

**Full config.toml with all options:**

```toml
[project]
name = "my-agent"          # Required. Identifies the project in the UI and logs.
version = "0.1.0"          # Optional. Default: "0.0.0"

[storage]
backend = "local"          # "local" | "s3" | "gcs". Default: "local"
path = ".pearity"          # Default: ".pearity"
compression = "gzip"       # "gzip" | "none". Default: "gzip"
dedup = true               # Default: true

[ui]
port = 7700                # Default: 7700
open = false               # Auto-open browser. Default: false

[presets.fast]
provider = "openai"
model = "gpt-4o-mini"
temperature = 0.0

[presets.accurate]
provider = "openai"
model = "gpt-4o"
temperature = 0.0
```

Configuration can also be passed in code via `RunContext` constructor options, which take precedence over the config file for `branch` and `pearityDir`.

---

## Complete Examples

### Example 1: Basic Question-Answering Agent

A minimal agent that calls OpenAI once and records the run.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

async function main() {
  const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

  const query = "What is the capital of France?";

  const ctx = new RunContext({
    inputs: { query },
    config: { name: "qa-agent" },
    branch: "main",
  });

  const request = {
    model: "gpt-4o-mini",
    messages: [{ role: "user" as const, content: query }],
  };

  const response = await openai.chat.completions.create(request);
  const answer = response.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "fast",
    request,
    response,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: response.usage?.prompt_tokens ?? 0,
    completionTokens: response.usage?.completion_tokens ?? 0,
    costUsd: (response.usage?.total_tokens ?? 0) * 0.00000015,
  });

  ctx.addTag("example");

  const run = await ctx.finalize();
  console.log("Answer:", answer);
  console.log("Run captured:", run.id.slice(0, 7));
}

main().catch(console.error);
```

Run it and inspect the captured run:

```bash
npx ts-node basic-agent.ts
```

```
Answer: The capital of France is Paris.
Run captured: abc1234f
```

```bash
npx pearity log
```

```
abc1234f  main  just now  1 step  $0.000002  [example]
```

---

### Example 2: Multi-Model Pipeline

An agent that uses two model presets — a fast model for initial draft and an accurate model for refinement.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

async function main() {
  const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

  const userQuery = "Explain transformer attention mechanisms for a software engineer.";

  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "two-stage-explainer" },
    branch: "main",
  });

  // Stage 1: Fast model generates a rough draft.
  const draftRequest = {
    model: "gpt-4o-mini",
    messages: [
      { role: "user" as const, content: `Write a rough draft explaining: ${userQuery}` },
    ],
  };

  const draftResponse = await openai.chat.completions.create(draftRequest);
  const draft = draftResponse.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "fast",
    request: draftRequest,
    response: draftResponse,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: draftResponse.usage?.prompt_tokens ?? 0,
    completionTokens: draftResponse.usage?.completion_tokens ?? 0,
    costUsd: (draftResponse.usage?.total_tokens ?? 0) * 0.00000015,
  });

  // Stage 2: Accurate model refines the draft.
  const refineRequest = {
    model: "gpt-4o",
    messages: [
      { role: "user" as const, content: `Refine this explanation for clarity and accuracy:\n\n${draft}` },
    ],
  };

  const refineResponse = await openai.chat.completions.create(refineRequest);
  const finalAnswer = refineResponse.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "accurate",
    request: refineRequest,
    response: refineResponse,
    provider: "openai",
    modelId: "gpt-4o",
    promptTokens: refineResponse.usage?.prompt_tokens ?? 0,
    completionTokens: refineResponse.usage?.completion_tokens ?? 0,
    costUsd: (refineResponse.usage?.total_tokens ?? 0) * 0.000005,
  });

  // Record the post-processing step that formats the final output.
  ctx.recordComputation("format-output", { draft, refined: finalAnswer }, { answer: finalAnswer });

  const run = await ctx.finalize();
  console.log("Answer:", finalAnswer.slice(0, 120), "...");
  console.log("Run captured:", run.id.slice(0, 7), `(${run.steps.length} steps)`);
}

main().catch(console.error);
```

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  two-stage-explainer  main
  ├── model_call: "fast" [gpt-4o-mini] (0.6s, 245 tokens)
  ├── model_call: "accurate" [gpt-4o] (1.1s, 380 tokens)
  └── computation: "format-output"
```

---

### Example 3: Async Agent with trace()

Using `trace()` and `getActiveRun()` to instrument a multi-function async agent without threading a `RunContext` through every function.

```typescript
import OpenAI from 'openai';
import { trace, getActiveRun } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

// Helper that records a search tool call.
async function searchWeb(query: string): Promise<string[]> {
  const ctx = getActiveRun();
  const start = Date.now();

  // Simulate a web search API.
  const results = [
    `Result 1 for "${query}"`,
    `Result 2 for "${query}"`,
  ];

  ctx?.recordToolCall({
    name: "web_search",
    request: { query },
    response: { results },
    durationMs: Date.now() - start,
  });

  return results;
}

// Helper that calls the model and records the call.
async function callModel(systemPrompt: string, userMessage: string): Promise<string> {
  const ctx = getActiveRun();

  const request = {
    model: "gpt-4o-mini",
    messages: [
      { role: "system" as const, content: systemPrompt },
      { role: "user" as const, content: userMessage },
    ],
  };

  const response = await openai.chat.completions.create(request);

  ctx?.recordModelCall({
    preset: "fast",
    request,
    response,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: response.usage?.prompt_tokens ?? 0,
    completionTokens: response.usage?.completion_tokens ?? 0,
    costUsd: (response.usage?.total_tokens ?? 0) * 0.00000015,
  });

  return response.choices[0].message.content ?? "";
}

// The agent function, wrapped with trace() so every call is a captured run.
const runAgent = trace(
  async (userQuery: string): Promise<string> => {
    // Step 1: Search for context.
    const searchResults = await searchWeb(userQuery);
    const context = searchResults.join("\n");

    // Step 2: Generate an answer using search results.
    const answer = await callModel(
      "You are a helpful assistant. Use the provided context to answer the question.",
      `Context:\n${context}\n\nQuestion: ${userQuery}`,
    );

    return answer;
  },
  { name: "search-and-answer-agent" },
);

async function main() {
  const answer = await runAgent("What is TypeScript?");
  console.log("Answer:", answer);
  console.log("View runs: npx pearity log");
}

main().catch(console.error);
```

---

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| `Error: .pearity/ not found` | `pearity init` has not been run in the project directory | Run `npx pearity init --name my-agent` in the project root |
| `finalize() called before any steps` | `finalize()` was called on a `RunContext` with no recorded steps | Call at least one `recordModelCall`, `recordToolCall`, or `recordComputation` before `finalize()` |
| `getActiveRun()` returns `undefined` | The function calling `getActiveRun()` is not being invoked within a `trace()`-wrapped call or after `setActiveRun()` | Use `trace()` to wrap the top-level function, or call `setActiveRun(ctx)` before calling helper functions |
| Runs appear on wrong branch | `branch` is not being set and git HEAD is on an unexpected branch | Pass `branch: "main"` explicitly in `RunContext` options |
| Token counts are zero | Token counts were not extracted from the model response | Read `response.usage.prompt_tokens` and `response.usage.completion_tokens` from the OpenAI response and pass them to `recordModelCall` |
| `finalize()` hangs indefinitely | The `.pearity/` directory is on a slow or unavailable filesystem | Check that `pearityDir` points to a writable local directory |
