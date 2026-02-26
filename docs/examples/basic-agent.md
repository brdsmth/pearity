# Example: Basic Agent

> A complete runnable example of a question-answering agent that uses one OpenAI model call and one mock web search tool call, demonstrating how Pearity captures every step.

## Prerequisites

- Node.js 18 or later
- `npm install pearity@^0.1 openai@^4`
- `pearity init --name basic-agent` run in the project directory
- `OPENAI_API_KEY` set in your environment

## Full Code

Save this to `basic-agent.ts` and run it with `npx ts-node basic-agent.ts`.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

// Mock web search — replace with a real search API in production.
async function webSearch(query: string): Promise<string[]> {
  // Simulates a 120ms search API response.
  await new Promise((resolve) => setTimeout(resolve, 120));
  return [
    `[Result 1] "${query}" — Wikipedia: Comprehensive overview.`,
    `[Result 2] "${query}" — Recent news article from January 2024.`,
    `[Result 3] "${query}" — Academic paper with detailed analysis.`,
  ];
}

async function main() {
  const userQuery = "What is quantum entanglement?";

  // Create a RunContext to capture everything in this execution.
  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "basic-agent" },
    branch: "main",
  });

  console.log(`Question: ${userQuery}`);
  console.log("Searching the web...");

  // Step 1: Web search tool call.
  const searchStart = Date.now();
  const searchResults = await webSearch(userQuery);
  const searchDurationMs = Date.now() - searchStart;

  // Record the tool call step.
  ctx.recordToolCall({
    name: "web_search",
    request: { query: userQuery },
    response: { results: searchResults },
    durationMs: searchDurationMs,
  });

  console.log(`Found ${searchResults.length} results (${searchDurationMs}ms).`);
  console.log("Generating answer...");

  // Step 2: Model call to synthesize an answer from the search results.
  const modelRequest = {
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system" as const,
        content:
          "You are a knowledgeable assistant. Use the provided search results to give a clear, accurate answer in 2-3 sentences.",
      },
      {
        role: "user" as const,
        content: `Question: ${userQuery}\n\nSearch results:\n${searchResults.join("\n")}`,
      },
    ],
  };

  const modelResponse = await openai.chat.completions.create(modelRequest);
  const answer = modelResponse.choices[0].message.content ?? "";

  // Record the model call step.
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

  // Tag the run for easy filtering.
  ctx.addTag("example");

  // Finalize: write the run to .pearity/.
  const run = await ctx.finalize();

  console.log("\nAnswer:", answer);
  console.log("\n---");
  console.log(`Run captured: ${run.id.slice(0, 7)}`);
  console.log(`Steps: ${run.steps.length}`);
  console.log(`Tokens: ${run.timing.total_tokens}`);
  console.log(`Cost: $${run.timing.cost_estimate_usd.toFixed(6)}`);
  console.log("\nView this run:");
  console.log(`  npx pearity show ${run.id.slice(0, 7)} --steps`);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
```

## Running It

```bash
npx ts-node basic-agent.ts
```

```
Question: What is quantum entanglement?
Searching the web...
Found 3 results (122ms).
Generating answer...

Answer: Quantum entanglement is a phenomenon where two or more particles become correlated
in such a way that the quantum state of each particle cannot be described independently,
even when separated by large distances. Measuring one entangled particle instantly affects
its partner, regardless of the distance between them.

---
Run captured: abc1234f
Steps: 2
Tokens: 147
Cost: $0.000022

View this run:
  npx pearity show abc1234f --steps
```

Inspect the captured run:

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  basic-agent  main
  ├── tool_call:  "web_search" (0.122s)
  └── model_call: "fast" [gpt-4o-mini] (0.7s, 95pt+52ct)
```

View all runs:

```bash
npx pearity log --tag example
```

```
abc1234f  main  just now  2 steps  $0.000022  [example]
```

Start the web UI to explore the run visually:

```bash
npx pearity ui --open true
```

```
Pearity UI running at http://localhost:7700
```

## What Pearity Captured

Pearity recorded two steps in this run:

1. **tool_call: web_search** — The exact query sent to the search API and the exact results returned, stored as content-addressed blobs. If you run the agent again with the same query and get the same results, the tool call step will have the same content hash.

2. **model_call: fast** — The complete request (including the full system prompt and the search results in the user message) and the complete response from OpenAI, plus token counts and cost. The `preset: "fast"` label means you can track all "fast" model calls across different runs, even if you later change the underlying model from `gpt-4o-mini` to something else.

Because both steps are content-addressed, running `pearity diff` against a future run immediately shows whether the search results changed, whether the model produced a different response, and by how many tokens the cost shifted.
