# Example: Multi-Model Pipeline

> A complete runnable example of an agent that uses two model presets — `fast` (gpt-4o-mini) for a first-pass draft and `accurate` (gpt-4o) for refinement — demonstrating how Pearity's preset system decouples your code from specific vendor models.

## Prerequisites

- Node.js 18 or later
- `npm install pearity@^0.1 openai@^4`
- `pearity init --name multi-model-agent` run in the project directory
- `OPENAI_API_KEY` set in your environment

## How Presets Work

A preset is a string label — like `"fast"` or `"accurate"` — that you choose when calling `recordModelCall`. The label appears in `pearity log`, `pearity show`, and `pearity diff` output. When you switch from `gpt-4o-mini` to a different model, you change the `model` argument in your OpenAI call but leave the preset name the same. This means diffs show "model_call:fast changed" and you can trace cost changes back to the specific preset without renaming anything in your codebase.

## Full Code

Save this to `multi-model-agent.ts` and run it with `npx ts-node multi-model-agent.ts`.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

// Cost per token (USD) for each model at time of writing.
const COST_PER_TOKEN: Record<string, { input: number; output: number }> = {
  "gpt-4o-mini": { input: 0.00000015, output: 0.0000006 },
  "gpt-4o":      { input: 0.0000025,  output: 0.00001   },
};

function estimateCost(modelId: string, promptTokens: number, completionTokens: number): number {
  const rates = COST_PER_TOKEN[modelId];
  if (!rates) return 0;
  return promptTokens * rates.input + completionTokens * rates.output;
}

async function main() {
  const topic = "How transformer self-attention differs from RNN hidden states";

  console.log(`Topic: ${topic}`);
  console.log("Stage 1: Fast model generating draft...");

  // Create a RunContext that captures this two-stage pipeline.
  const ctx = new RunContext({
    inputs: { topic },
    config: { name: "multi-model-explainer" },
    branch: "main",
  });

  // Stage 1: Fast model (gpt-4o-mini) generates a rough draft quickly.
  const draftRequest = {
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system" as const,
        content:
          "You are a technical writer. Generate a rough draft explanation of the given topic for a software engineer audience. Focus on getting the key points down; don't worry about polish.",
      },
      {
        role: "user" as const,
        content: topic,
      },
    ],
    temperature: 0.3,
  };

  const draftResponse = await openai.chat.completions.create(draftRequest);
  const draft = draftResponse.choices[0].message.content ?? "";

  // Record Stage 1 with preset "fast".
  ctx.recordModelCall({
    preset: "fast",
    request: draftRequest,
    response: draftResponse,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: draftResponse.usage?.prompt_tokens ?? 0,
    completionTokens: draftResponse.usage?.completion_tokens ?? 0,
    costUsd: estimateCost(
      "gpt-4o-mini",
      draftResponse.usage?.prompt_tokens ?? 0,
      draftResponse.usage?.completion_tokens ?? 0,
    ),
  });

  console.log(
    `Draft generated (${draftResponse.usage?.total_tokens ?? 0} tokens, ` +
    `$${estimateCost("gpt-4o-mini", draftResponse.usage?.prompt_tokens ?? 0, draftResponse.usage?.completion_tokens ?? 0).toFixed(6)}).`
  );

  // Record the intermediate computation that passes the draft to Stage 2.
  ctx.recordComputation(
    "prepare-refinement-input",
    { draft },
    { refinement_prompt: `Please refine and polish this technical explanation:\n\n${draft}` },
  );

  console.log("Stage 2: Accurate model refining draft...");

  // Stage 2: Accurate model (gpt-4o) refines the draft with higher quality.
  const refineRequest = {
    model: "gpt-4o",
    messages: [
      {
        role: "system" as const,
        content:
          "You are a senior technical editor. Refine the provided draft explanation to be clear, accurate, and well-structured. The audience is experienced software engineers learning about ML.",
      },
      {
        role: "user" as const,
        content: `Please refine and polish this technical explanation:\n\n${draft}`,
      },
    ],
    temperature: 0.1,
  };

  const refineResponse = await openai.chat.completions.create(refineRequest);
  const finalExplanation = refineResponse.choices[0].message.content ?? "";

  // Record Stage 2 with preset "accurate".
  ctx.recordModelCall({
    preset: "accurate",
    request: refineRequest,
    response: refineResponse,
    provider: "openai",
    modelId: "gpt-4o",
    promptTokens: refineResponse.usage?.prompt_tokens ?? 0,
    completionTokens: refineResponse.usage?.completion_tokens ?? 0,
    costUsd: estimateCost(
      "gpt-4o",
      refineResponse.usage?.prompt_tokens ?? 0,
      refineResponse.usage?.completion_tokens ?? 0,
    ),
  });

  console.log(
    `Refinement complete (${refineResponse.usage?.total_tokens ?? 0} tokens, ` +
    `$${estimateCost("gpt-4o", refineResponse.usage?.prompt_tokens ?? 0, refineResponse.usage?.completion_tokens ?? 0).toFixed(6)}).`
  );

  ctx.addTag("multi-model");

  // Finalize: write the run to .pearity/.
  const run = await ctx.finalize();

  const totalCost = run.timing.cost_estimate_usd;
  console.log("\n=== Final Explanation ===");
  console.log(finalExplanation);
  console.log("\n=== Run Summary ===");
  console.log(`Run ID:   ${run.id.slice(0, 7)}`);
  console.log(`Steps:    ${run.steps.length} (1 draft + 1 computation + 1 refinement)`);
  console.log(`Tokens:   ${run.timing.total_tokens} total`);
  console.log(`Cost:     $${totalCost.toFixed(6)}`);
  console.log(`\nInspect: npx pearity show ${run.id.slice(0, 7)} --steps`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
```

## Running It

```bash
npx ts-node multi-model-agent.ts
```

```
Topic: How transformer self-attention differs from RNN hidden states
Stage 1: Fast model generating draft...
Draft generated (312 tokens, $0.000141).
Stage 2: Accurate model refining draft...
Refinement complete (425 tokens, $0.004063).

=== Final Explanation ===
Transformer self-attention and RNN hidden states both aggregate past information,
but they do so in fundamentally different ways...
[full explanation here]

=== Run Summary ===
Run ID:   abc1234f
Steps:    3 (1 draft + 1 computation + 1 refinement)
Tokens:   737 total
Cost:     $0.004204

Inspect: npx pearity show abc1234f --steps
```

Inspect the step tree:

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  multi-model-explainer  main
  ├── model_call:  "fast"     [gpt-4o-mini] (0.6s, 198pt+114ct)
  ├── computation: "prepare-refinement-input"
  └── model_call:  "accurate" [gpt-4o]      (1.4s, 225pt+200ct)
```

## Switching Models Without Changing Code

The power of presets is visible when you switch models. To move Stage 1 from `gpt-4o-mini` to `claude-3-5-haiku-20241022`:

1. Change the `model` field in `draftRequest` to the Anthropic model name.
2. Change the OpenAI API call to `anthropic.messages.create(...)`.
3. Leave `preset: "fast"` unchanged.

The next run will show:

```bash
npx pearity diff abc1234f newrunid
```

```
Diff: abc1234f → newrunid

Steps: 3 → 3
  [0] model_call "fast"                   content: changed
  [1] computation "prepare-refinement-input" content: changed
  [2] model_call "accurate"               content: changed

Tokens:
  prompt:     198 → 210  (+12)
  completion: 314 → 298  (-16)
  total:      512 → 508  (-4)

Cost:
  $0.004204 → $0.003872  (-$0.000332)
```

The diff clearly shows that the `fast` step changed (different provider), the computation changed (because the draft text changed), and the `accurate` step changed (different input from the new draft). No code label changes were needed.

## What Pearity Captured

Three steps are recorded in this run:

1. **model_call:fast** — The complete gpt-4o-mini request and response, including the system prompt asking for a rough draft, and the draft text that was produced.

2. **computation:prepare-refinement-input** — The intermediate step where the draft text is formatted into the refinement prompt. If you change the prompt template between runs, this step's content hash changes, and the diff shows it immediately.

3. **model_call:accurate** — The complete gpt-4o request and response, including the full draft in the user message, and the refined explanation that was produced. The higher per-token cost is visible in the step's recorded cost.
