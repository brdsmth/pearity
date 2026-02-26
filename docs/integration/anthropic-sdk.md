# Pearity + Anthropic SDK Integration

> How to add Pearity tracing to an existing Anthropic SDK application — both manual wrapping with `recordModelCall` and automatic patching with `instrument()`.

<!-- LLM-IMPORTANT: Use recordModelCall() after every anthropic.messages.create() call. Pass the exact request object and response object. Extract token counts from response.usage.input_tokens and response.usage.output_tokens. Streaming is not supported by instrument(); use manual recording for streaming calls. -->

## Before (Without Pearity)

A typical Anthropic SDK application with one model call and one tool call:

```typescript
import Anthropic from '@anthropic-ai/sdk';

const anthropic = new Anthropic({ apiKey: process.env.ANTHROPIC_API_KEY });

async function summarizeDocument(document: string): Promise<string> {
  // Step 1: Extract key points from the document.
  const extractResponse = await anthropic.messages.create({
    model: "claude-3-5-haiku-20241022",
    max_tokens: 512,
    system: "Extract the three most important points from the document as a bullet list.",
    messages: [
      { role: "user", content: document },
    ],
  });

  const keyPoints = extractResponse.content[0].type === "text"
    ? extractResponse.content[0].text
    : "";

  // Step 2: Write a final summary using the key points.
  const summaryResponse = await anthropic.messages.create({
    model: "claude-3-5-sonnet-20241022",
    max_tokens: 256,
    system: "Write a concise one-paragraph summary from the provided key points.",
    messages: [
      { role: "user", content: keyPoints },
    ],
  });

  return summaryResponse.content[0].type === "text"
    ? summaryResponse.content[0].text
    : "";
}

const summary = await summarizeDocument("Q3 revenue rose 18% year-over-year, driven by cloud services...");
console.log(summary);
```

## After (With Pearity)

The same application with Pearity tracing added. Every added line is marked with `// <- ADDED`.

```typescript
import Anthropic from '@anthropic-ai/sdk';
import { RunContext } from 'pearity'; // <- ADDED

const anthropic = new Anthropic({ apiKey: process.env.ANTHROPIC_API_KEY });

async function summarizeDocument(document: string): Promise<string> {
  // <- ADDED: Create a run context for this execution.
  const ctx = new RunContext({                       // <- ADDED
    inputs: { document_length: document.length },   // <- ADDED
    config: { name: "document-summarizer" },        // <- ADDED
    branch: "main",                                 // <- ADDED
  });                                               // <- ADDED

  // Step 1: Extract key points from the document.
  const extractRequest = {                     // <- CHANGED: extracted to variable
    model: "claude-3-5-haiku-20241022",
    max_tokens: 512,
    system: "Extract the three most important points from the document as a bullet list.",
    messages: [
      { role: "user" as const, content: document },
    ],
  };
  const extractResponse = await anthropic.messages.create(extractRequest);

  // <- ADDED: Record the extraction model call.
  ctx.recordModelCall({                                                // <- ADDED
    preset: "fast",                                                    // <- ADDED
    request: extractRequest,                                           // <- ADDED
    response: extractResponse,                                         // <- ADDED
    provider: "anthropic",                                             // <- ADDED
    modelId: "claude-3-5-haiku-20241022",                              // <- ADDED
    promptTokens: extractResponse.usage.input_tokens,                  // <- ADDED
    completionTokens: extractResponse.usage.output_tokens,             // <- ADDED
    costUsd: extractResponse.usage.input_tokens * 0.0000008            // <- ADDED
           + extractResponse.usage.output_tokens * 0.000004,           // <- ADDED
  });                                                                  // <- ADDED

  const keyPoints = extractResponse.content[0].type === "text"
    ? extractResponse.content[0].text
    : "";

  // Step 2: Write a final summary using the key points.
  const summaryRequest = {                     // <- CHANGED: extracted to variable
    model: "claude-3-5-sonnet-20241022",
    max_tokens: 256,
    system: "Write a concise one-paragraph summary from the provided key points.",
    messages: [
      { role: "user" as const, content: keyPoints },
    ],
  };
  const summaryResponse = await anthropic.messages.create(summaryRequest);

  // <- ADDED: Record the summary model call.
  ctx.recordModelCall({                                                // <- ADDED
    preset: "accurate",                                                // <- ADDED
    request: summaryRequest,                                           // <- ADDED
    response: summaryResponse,                                         // <- ADDED
    provider: "anthropic",                                             // <- ADDED
    modelId: "claude-3-5-sonnet-20241022",                             // <- ADDED
    promptTokens: summaryResponse.usage.input_tokens,                  // <- ADDED
    completionTokens: summaryResponse.usage.output_tokens,             // <- ADDED
    costUsd: summaryResponse.usage.input_tokens * 0.000003             // <- ADDED
           + summaryResponse.usage.output_tokens * 0.000015,           // <- ADDED
  });                                                                  // <- ADDED

  await ctx.finalize(); // <- ADDED: Write the run to .pearity/

  return summaryResponse.content[0].type === "text"
    ? summaryResponse.content[0].text
    : "";
}

const summary = await summarizeDocument("Q3 revenue rose 18% year-over-year, driven by cloud services...");
console.log(summary);
```

## What Changed

- **Import added:** `import { RunContext } from 'pearity'` at the top of the file.
- **RunContext created:** `new RunContext({ inputs, config, branch })` at the start of the function.
- **Request objects extracted:** Each `anthropic.messages.create()` argument was moved to a named `const` so it can be passed to both `create()` and `recordModelCall()`.
- **`recordModelCall` called:** After each Anthropic response, token counts are read from `response.usage.input_tokens` and `response.usage.output_tokens` (note: Anthropic uses `input_tokens`/`output_tokens`, not `prompt_tokens`/`completion_tokens`).
- **`ctx.finalize()` called:** Before the function returns, to persist the run.

## Verifying It Works

```bash
npx pearity log
```

```
abc1234f  main  just now  2 steps  $0.000312  []
```

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  document-summarizer  main
  ├── model_call: "fast"     [claude-3-5-haiku-20241022]  (0.7s, 120pt+48ct)
  └── model_call: "accurate" [claude-3-5-sonnet-20241022] (1.2s, 55pt+32ct)
```

## Using tool_use with Anthropic

Anthropic's API uses a `tool_use` content block for tool calls. Record each tool call using `recordToolCall`:

```typescript
import Anthropic from '@anthropic-ai/sdk';
import { RunContext } from 'pearity';

const anthropic = new Anthropic({ apiKey: process.env.ANTHROPIC_API_KEY });

async function agentWithTools(userQuery: string): Promise<string> {
  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "tool-using-agent" },
  });

  const tools: Anthropic.Tool[] = [
    {
      name: "get_weather",
      description: "Get the current weather for a location.",
      input_schema: {
        type: "object" as const,
        properties: {
          location: { type: "string", description: "City name" },
        },
        required: ["location"],
      },
    },
  ];

  // First model call: let the model decide to use a tool.
  const firstRequest = {
    model: "claude-3-5-haiku-20241022",
    max_tokens: 1024,
    tools,
    messages: [{ role: "user" as const, content: userQuery }],
  };
  const firstResponse = await anthropic.messages.create(firstRequest);

  ctx.recordModelCall({
    preset: "fast",
    request: firstRequest,
    response: firstResponse,
    provider: "anthropic",
    modelId: "claude-3-5-haiku-20241022",
    promptTokens: firstResponse.usage.input_tokens,
    completionTokens: firstResponse.usage.output_tokens,
    costUsd: firstResponse.usage.input_tokens * 0.0000008
            + firstResponse.usage.output_tokens * 0.000004,
  });

  // Extract tool use blocks and execute each tool.
  const toolUseBlocks = firstResponse.content.filter(
    (block): block is Anthropic.ToolUseBlock => block.type === "tool_use"
  );

  const toolResults: Anthropic.ToolResultBlockParam[] = [];
  for (const toolUse of toolUseBlocks) {
    const toolStart = Date.now();

    // Execute the tool (mocked here).
    const toolInput = toolUse.input as { location: string };
    const toolOutput = { temperature: 22, condition: "sunny", location: toolInput.location };

    ctx.recordToolCall({
      name: toolUse.name,
      request: toolUse.input,
      response: toolOutput,
      durationMs: Date.now() - toolStart,
    });

    toolResults.push({
      type: "tool_result",
      tool_use_id: toolUse.id,
      content: JSON.stringify(toolOutput),
    });
  }

  // Second model call: synthesize the answer with tool results.
  const secondRequest = {
    model: "claude-3-5-haiku-20241022",
    max_tokens: 512,
    tools,
    messages: [
      { role: "user" as const, content: userQuery },
      { role: "assistant" as const, content: firstResponse.content },
      { role: "user" as const, content: toolResults },
    ],
  };
  const secondResponse = await anthropic.messages.create(secondRequest);

  ctx.recordModelCall({
    preset: "fast",
    request: secondRequest,
    response: secondResponse,
    provider: "anthropic",
    modelId: "claude-3-5-haiku-20241022",
    promptTokens: secondResponse.usage.input_tokens,
    completionTokens: secondResponse.usage.output_tokens,
    costUsd: secondResponse.usage.input_tokens * 0.0000008
            + secondResponse.usage.output_tokens * 0.000004,
  });

  await ctx.finalize();

  const textBlock = secondResponse.content.find(b => b.type === "text");
  return textBlock?.type === "text" ? textBlock.text : "";
}

const answer = await agentWithTools("What is the weather in Paris right now?");
console.log(answer);
```

## Streaming Note

`instrument()` auto-patching does not support streaming responses. For streaming calls using `anthropic.messages.stream()`, collect the full response and then record it manually:

```typescript
import Anthropic from '@anthropic-ai/sdk';
import { RunContext } from 'pearity';

const anthropic = new Anthropic({ apiKey: process.env.ANTHROPIC_API_KEY });
const ctx = new RunContext({ config: { name: "streaming-agent" } });

const request = {
  model: "claude-3-5-haiku-20241022",
  max_tokens: 256,
  messages: [{ role: "user" as const, content: "Write a haiku about version control." }],
};

// Use the streaming helper, which accumulates the full message for you.
const stream = anthropic.messages.stream(request);
for await (const text of stream.textStream) {
  process.stdout.write(text);
}
process.stdout.write("\n");

// getFinalMessage() returns the complete assembled response with usage.
const finalMessage = await stream.getFinalMessage();

ctx.recordModelCall({
  preset: "fast",
  request,
  response: finalMessage,
  provider: "anthropic",
  modelId: "claude-3-5-haiku-20241022",
  promptTokens: finalMessage.usage.input_tokens,
  completionTokens: finalMessage.usage.output_tokens,
  costUsd: finalMessage.usage.input_tokens * 0.0000008
          + finalMessage.usage.output_tokens * 0.000004,
});

await ctx.finalize();
```

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| TypeScript error on `response.usage.input_tokens` | Type narrowing issue | The Anthropic SDK guarantees `usage` is present on all non-streaming responses. If TypeScript complains, assert: `response.usage!.input_tokens`. |
| Token costs appear incorrect | Cost per token varies by model | Haiku: input $0.0000008/token, output $0.000004/token. Sonnet: input $0.000003/token, output $0.000015/token. Opus: input $0.000015/token, output $0.000075/token. |
| `ctx.finalize()` never called in error paths | Exception thrown before `finalize()` | Wrap the function body in `try/finally` and call `ctx.finalize()` in the `finally` block. |
| `Error: Cannot find module 'pearity'` | Package not installed | Run `npm install pearity@^0.1` in the project directory. |
