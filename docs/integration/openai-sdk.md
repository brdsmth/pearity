# Pearity + OpenAI SDK Integration

> How to add Pearity tracing to an existing OpenAI SDK application — both manual wrapping with `recordModelCall` and automatic patching with `instrument()`.

<!-- LLM-IMPORTANT: Use recordModelCall() after every openai.chat.completions.create() call. Pass the exact request object and response object. Extract token counts from response.usage. Streaming is not supported by instrument(); use manual recording for streaming calls. -->

## Before (Without Pearity)

A typical OpenAI SDK application with one model call and one tool call:

```typescript
import OpenAI from 'openai';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

async function answerWithSearch(userQuery: string): Promise<string> {
  // Step 1: Call the model to decide what to search for.
  const planResponse = await openai.chat.completions.create({
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system",
        content: "You are a research assistant. Given a question, output a single search query.",
      },
      { role: "user", content: userQuery },
    ],
  });
  const searchQuery = planResponse.choices[0].message.content ?? userQuery;

  // Step 2: Run the search (mocked here).
  const searchResults = [`Result 1 for: ${searchQuery}`, `Result 2 for: ${searchQuery}`];

  // Step 3: Call the model to synthesize an answer from results.
  const answerResponse = await openai.chat.completions.create({
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system",
        content: "Answer the user's question using the provided search results.",
      },
      {
        role: "user",
        content: `Question: ${userQuery}\n\nSearch results:\n${searchResults.join("\n")}`,
      },
    ],
  });

  return answerResponse.choices[0].message.content ?? "";
}

const answer = await answerWithSearch("What is the current population of Tokyo?");
console.log(answer);
```

## After (With Pearity)

The same application with Pearity tracing added. Every added line is marked with `// <- ADDED`.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity'; // <- ADDED

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

async function answerWithSearch(userQuery: string): Promise<string> {
  // <- ADDED: Create a run context that captures this entire execution.
  const ctx = new RunContext({                                    // <- ADDED
    inputs: { query: userQuery },                                // <- ADDED
    config: { name: "research-assistant" },                      // <- ADDED
    branch: "main",                                              // <- ADDED
  });                                                            // <- ADDED

  // Step 1: Call the model to decide what to search for.
  const planRequest = {                           // <- CHANGED: extracted to variable
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system" as const,
        content: "You are a research assistant. Given a question, output a single search query.",
      },
      { role: "user" as const, content: userQuery },
    ],
  };
  const planResponse = await openai.chat.completions.create(planRequest);
  const searchQuery = planResponse.choices[0].message.content ?? userQuery;

  // <- ADDED: Record the planning model call.
  ctx.recordModelCall({                                          // <- ADDED
    preset: "fast",                                              // <- ADDED
    request: planRequest,                                        // <- ADDED
    response: planResponse,                                      // <- ADDED
    provider: "openai",                                          // <- ADDED
    modelId: "gpt-4o-mini",                                      // <- ADDED
    promptTokens: planResponse.usage?.prompt_tokens ?? 0,        // <- ADDED
    completionTokens: planResponse.usage?.completion_tokens ?? 0, // <- ADDED
    costUsd: (planResponse.usage?.total_tokens ?? 0) * 0.00000015, // <- ADDED
  });                                                            // <- ADDED

  // Step 2: Run the search (mocked here).
  const searchStart = Date.now();                                // <- ADDED
  const searchResults = [`Result 1 for: ${searchQuery}`, `Result 2 for: ${searchQuery}`];

  // <- ADDED: Record the tool call.
  ctx.recordToolCall({                                           // <- ADDED
    name: "web_search",                                          // <- ADDED
    request: { query: searchQuery },                             // <- ADDED
    response: { results: searchResults },                        // <- ADDED
    durationMs: Date.now() - searchStart,                        // <- ADDED
  });                                                            // <- ADDED

  // Step 3: Call the model to synthesize an answer from results.
  const answerRequest = {                         // <- CHANGED: extracted to variable
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system" as const,
        content: "Answer the user's question using the provided search results.",
      },
      {
        role: "user" as const,
        content: `Question: ${userQuery}\n\nSearch results:\n${searchResults.join("\n")}`,
      },
    ],
  };
  const answerResponse = await openai.chat.completions.create(answerRequest);

  // <- ADDED: Record the synthesis model call.
  ctx.recordModelCall({                                            // <- ADDED
    preset: "fast",                                               // <- ADDED
    request: answerRequest,                                       // <- ADDED
    response: answerResponse,                                     // <- ADDED
    provider: "openai",                                           // <- ADDED
    modelId: "gpt-4o-mini",                                       // <- ADDED
    promptTokens: answerResponse.usage?.prompt_tokens ?? 0,       // <- ADDED
    completionTokens: answerResponse.usage?.completion_tokens ?? 0, // <- ADDED
    costUsd: (answerResponse.usage?.total_tokens ?? 0) * 0.00000015, // <- ADDED
  });                                                             // <- ADDED

  await ctx.finalize(); // <- ADDED: Write the run to .pearity/

  return answerResponse.choices[0].message.content ?? "";
}

const answer = await answerWithSearch("What is the current population of Tokyo?");
console.log(answer);
```

## What Changed

- **Import added:** `import { RunContext } from 'pearity'` at the top of the file.
- **RunContext created:** `new RunContext({ inputs, config, branch })` at the start of the function.
- **Request objects extracted:** Each `openai.chat.completions.create()` call's argument was moved to a named `const` so the same object can be passed to both `create()` and `recordModelCall()`.
- **`recordModelCall` called:** After each model response, the request and response objects are passed to `ctx.recordModelCall()` along with token counts from `response.usage`.
- **`recordToolCall` called:** The mock search call is recorded with its input and output.
- **`ctx.finalize()` called:** At the end of the function, before returning, to persist the run to `.pearity/`.

## Verifying It Works

```bash
npx pearity log
```

```
abc1234f  main  just now  3 steps  $0.000048  []
```

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  research-assistant  main
  ├── model_call: "fast" [gpt-4o-mini] (0.4s, 28pt+12ct)
  ├── tool_call:  "web_search" (0.001s)
  └── model_call: "fast" [gpt-4o-mini] (0.5s, 62pt+38ct)
```

## Streaming Note

`instrument()` auto-patching does not support streaming responses. If you use `openai.chat.completions.create({ stream: true })`, you must use manual recording as shown above — collect the full streamed response, then call `ctx.recordModelCall()` with the assembled content.

```typescript
import OpenAI from 'openai';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });
const ctx = new RunContext({ config: { name: "streaming-agent" } });

const request = {
  model: "gpt-4o-mini",
  messages: [{ role: "user" as const, content: "Tell me a short joke." }],
  stream: true as const,
};

const stream = await openai.chat.completions.create(request);

let fullContent = "";
let promptTokens = 0;
let completionTokens = 0;

for await (const chunk of stream) {
  const delta = chunk.choices[0]?.delta?.content ?? "";
  fullContent += delta;
  process.stdout.write(delta);

  // The last chunk contains usage when stream_options.include_usage is set.
  if (chunk.usage) {
    promptTokens = chunk.usage.prompt_tokens ?? 0;
    completionTokens = chunk.usage.completion_tokens ?? 0;
  }
}

process.stdout.write("\n");

// Reconstruct a response-like object for recording.
const reconstructedResponse = {
  id: "streamed",
  object: "chat.completion",
  choices: [{ message: { role: "assistant", content: fullContent }, finish_reason: "stop", index: 0 }],
  usage: { prompt_tokens: promptTokens, completion_tokens: completionTokens, total_tokens: promptTokens + completionTokens },
};

ctx.recordModelCall({
  preset: "fast",
  request,
  response: reconstructedResponse,
  provider: "openai",
  modelId: "gpt-4o-mini",
  promptTokens,
  completionTokens,
  costUsd: (promptTokens + completionTokens) * 0.00000015,
});

await ctx.finalize();
```

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| Token counts are `0` in `pearity log` | `response.usage` is `undefined` | OpenAI only returns `usage` when not streaming, or when `stream_options: { include_usage: true }` is set for streaming. Add `stream_options: { include_usage: true }` or read `usage` from the last stream chunk. |
| `recordModelCall` is called but `pearity log` shows no runs | `ctx.finalize()` was never called | Ensure `await ctx.finalize()` is called at the end of every code path, including error paths. Use `try/finally` to guarantee it runs. |
| `Error: Cannot find module 'pearity'` | Package not installed | Run `npm install pearity@^0.1` in the project directory. |
| Runs appear but `.pearity/` is in wrong directory | Default `pearityDir` is `cwd + "/.pearity"` and the process cwd differs from the project root | Pass `pearityDir: "/absolute/path/to/project/.pearity"` to `RunContext`. |
