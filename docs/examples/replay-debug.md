# Example: Replay and Debug

> A complete runnable example showing how to capture a good run, intentionally introduce a regression, use `pearity diff` to identify the change, and use `pearity replay --mode frozen` to reproduce the original behavior.

## Prerequisites

- Node.js 18 or later
- `npm install pearity@^0.1 openai@^4`
- `pearity init --name debug-agent` run in the project directory
- `OPENAI_API_KEY` set in your environment

## Overview

This example walks through the full debug workflow:

1. Capture a known-good run.
2. Change the agent (introduce a regression: a worse system prompt).
3. Capture the regressed run.
4. Use `pearity diff` to see exactly what changed.
5. Use `pearity replay --mode frozen` to reproduce the original run's outputs.

## Step 1: The Known-Good Agent

Save this to `agent-v1.ts`. This is the original, working version.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

async function runAgentV1(userQuery: string): Promise<string> {
  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "debug-agent" },
    branch: "main",
  });

  // Good system prompt: specific, instructive, gives clear format constraints.
  const systemPrompt =
    "You are a precise technical assistant. Answer questions about programming " +
    "concisely in 2-3 sentences. Include a concrete example if applicable.";

  const modelRequest = {
    model: "gpt-4o-mini",
    messages: [
      { role: "system" as const, content: systemPrompt },
      { role: "user" as const, content: userQuery },
    ],
    temperature: 0,
  };

  const modelResponse = await openai.chat.completions.create(modelRequest);
  const answer = modelResponse.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "fast",
    request: modelRequest,
    response: modelResponse,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: modelResponse.usage?.prompt_tokens ?? 0,
    completionTokens: modelResponse.usage?.completion_tokens ?? 0,
    costUsd: (modelResponse.usage?.total_tokens ?? 0) * 0.00000015,
  });

  ctx.addTag("v1");
  const run = await ctx.finalize();
  console.log(`[v1] Run captured: ${run.id.slice(0, 7)}`);
  console.log(`[v1] Tokens: ${run.timing.total_tokens}`);
  return answer;
}

const answer = await runAgentV1("What is a closure in JavaScript?");
console.log(`\nAnswer:\n${answer}`);
```

Run the v1 agent to capture the baseline:

```bash
npx ts-node agent-v1.ts
```

```
[v1] Run captured: abc1234f
[v1] Tokens: 118

Answer:
A closure in JavaScript is a function that retains access to its outer (enclosing)
scope even after the outer function has returned. For example, a counter function
that returns an inner function can increment a variable from the outer scope each
time it is called.
```

Note the run ID (`abc1234f`) for the diff later.

## Step 2: The Regressed Agent

Save this to `agent-v2.ts`. This simulates a developer accidentally replacing the specific system prompt with a vague one.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

async function runAgentV2(userQuery: string): Promise<string> {
  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "debug-agent" },
    branch: "main",
  });

  // Regressed system prompt: vague, no format constraints, no domain focus.
  // This causes longer, less focused responses.
  const systemPrompt = "You are a helpful assistant.";

  const modelRequest = {
    model: "gpt-4o-mini",
    messages: [
      { role: "system" as const, content: systemPrompt },
      { role: "user" as const, content: userQuery },
    ],
    temperature: 0,
  };

  const modelResponse = await openai.chat.completions.create(modelRequest);
  const answer = modelResponse.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "fast",
    request: modelRequest,
    response: modelResponse,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: modelResponse.usage?.prompt_tokens ?? 0,
    completionTokens: modelResponse.usage?.completion_tokens ?? 0,
    costUsd: (modelResponse.usage?.total_tokens ?? 0) * 0.00000015,
  });

  ctx.addTag("v2");
  const run = await ctx.finalize();
  console.log(`[v2] Run captured: ${run.id.slice(0, 7)}`);
  console.log(`[v2] Tokens: ${run.timing.total_tokens}`);
  return answer;
}

const answer = await runAgentV2("What is a closure in JavaScript?");
console.log(`\nAnswer:\n${answer}`);
```

Run the v2 agent to capture the regression:

```bash
npx ts-node agent-v2.ts
```

```
[v2] Run captured: def5678a
[v2] Tokens: 247

Answer:
A closure in JavaScript is a feature where an inner function has access to the outer
(enclosing) function's variables. This happens because JavaScript functions form closures
over the scope in which they are defined...
[longer, less focused response continues for several more sentences]
```

Note the run ID (`def5678a`) for the diff.

## Step 3: Diff the Two Runs

Use `pearity diff` to see exactly what changed between the good run and the regressed run.

```bash
npx pearity diff abc1234f def5678a
```

```
Diff: abc1234f → def5678a

Inputs:
  (unchanged)

Config:
  (unchanged)

Steps: 1 → 1
  [0] model_call "fast"   content: changed

Tokens:
  prompt:      48 → 36  (-12)
  completion:  70 → 211  (+141)
  total:       118 → 247  (+129)

Cost:
  $0.000018 → $0.000037  (+$0.000019)
```

The diff immediately reveals the problem:

- The model_call step **content changed** — the request body is different.
- **Prompt tokens decreased by 12** — this is the shorter system prompt (fewer words).
- **Completion tokens increased by 141** — the model is producing much longer, less focused answers without format constraints.

The step content changed, which means the request is different. Use `pearity show` to inspect the actual step content:

```bash
npx pearity show abc1234f --steps --json | jq '.steps[0].model_call'
```

```json
{
  "preset": "fast",
  "request_hash": "reqhash111aaa",
  "response_hash": "reshash111bbb",
  "provider": "openai",
  "model_id": "gpt-4o-mini",
  "fingerprint": "",
  "usage": { "prompt_tokens": 48, "completion_tokens": 70, "total_tokens": 118 }
}
```

```bash
npx pearity show def5678a --steps --json | jq '.steps[0].model_call'
```

```json
{
  "preset": "fast",
  "request_hash": "reqhash222zzz",
  "response_hash": "reshash222yyy",
  "provider": "openai",
  "model_id": "gpt-4o-mini",
  "fingerprint": "",
  "usage": { "prompt_tokens": 36, "completion_tokens": 211, "total_tokens": 247 }
}
```

The different `request_hash` values confirm that the request content changed. The shorter system prompt (`"You are a helpful assistant."` vs the detailed v1 prompt) caused fewer prompt tokens and a much longer, lower-quality completion.

## Step 4: Replay the Good Run in Frozen Mode

Before reverting the code, use `pearity replay --mode frozen` to confirm that replaying the v1 run produces the original outputs. In frozen mode, Pearity serves the stored step outputs without making any API calls.

```bash
npx pearity replay abc1234f --mode frozen
```

```
Replaying run abc1234f in frozen mode...
  [1/1] model_call "fast"  → served from store (118 tokens)
Replay complete. New run: xyz9999a (parent: abc1234f)
```

The replay run (`xyz9999a`) is a new run record that serves the stored outputs from `abc1234f`. Use it to verify:

```bash
npx pearity diff abc1234f xyz9999a
```

```
Diff: abc1234f → xyz9999a

Inputs:
  (unchanged)

Config:
  (unchanged)

Steps: 1 → 1
  [0] model_call "fast"   content: unchanged

Tokens:
  (unchanged)

Cost:
  (unchanged)
```

The diff shows `content: unchanged` — the replay exactly reproduced the original run. This confirms that the v1 agent behavior is recoverable and the regression is in the code, not in a non-deterministic model response.

## Step 5: Verify the Fix

Revert the system prompt in your agent code to the v1 version and run it again:

```bash
npx ts-node agent-v1.ts
```

```
[v1] Run captured: uvw8888b
[v1] Tokens: 121
```

Diff the new run against the original v1 run to confirm the fix:

```bash
npx pearity diff abc1234f uvw8888b
```

```
Diff: abc1234f → uvw8888b

Inputs:
  (unchanged)

Config:
  (unchanged)

Steps: 1 → 1
  [0] model_call "fast"   content: changed

Tokens:
  prompt:      48 → 48  (0)
  completion:  70 → 73  (+3)
  total:       118 → 121  (+3)

Cost:
  $0.000018 → $0.000018  (0)
```

The prompt tokens are back to 48 (same system prompt), and the completion tokens are 73 (slightly different because temperature=0 model responses can have minor variations). The step content still shows as `changed` because the response text differs slightly, but the token counts and cost confirm the fix is correct.

## Summary of Commands Used

```bash
# Capture the known-good run.
npx ts-node agent-v1.ts
# Output: Run captured: abc1234f

# Capture the regressed run.
npx ts-node agent-v2.ts
# Output: Run captured: def5678a

# Diff to identify the regression.
npx pearity diff abc1234f def5678a
# Shows: completion tokens +141, cost +$0.000019, content changed

# Replay the good run to verify reproducibility.
npx pearity replay abc1234f --mode frozen
# Output: New run: xyz9999a

# Confirm replay is identical to original.
npx pearity diff abc1234f xyz9999a
# Shows: content unchanged, tokens unchanged

# After fixing the code, capture a new run.
npx ts-node agent-v1.ts
# Output: Run captured: uvw8888b

# Confirm the fix restored expected behavior.
npx pearity diff abc1234f uvw8888b
# Shows: prompt tokens unchanged, cost unchanged
```
