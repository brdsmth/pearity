# Pearity + LangChain Integration

> How to add Pearity tracing to an existing LangChain application using a callback handler to capture model calls inside LangChain's execution pipeline.

<!-- LLM-IMPORTANT: LangChain does not expose raw request/response objects directly; use a BaseCallbackHandler to intercept LLM start/end events. Record each LLM call inside handleLLMEnd. Wrap the outer agent execution in a RunContext and call finalize() after the chain completes. -->

## Before (Without Pearity)

A typical LangChain application using ChatOpenAI with a simple search tool:

```typescript
import { ChatOpenAI } from "@langchain/openai";
import { AgentExecutor, createOpenAIFunctionsAgent } from "langchain/agents";
import { DynamicTool } from "@langchain/core/tools";
import { ChatPromptTemplate, MessagesPlaceholder } from "@langchain/core/prompts";

const llm = new ChatOpenAI({
  model: "gpt-4o-mini",
  temperature: 0,
  openAIApiKey: process.env.OPENAI_API_KEY,
});

const tools = [
  new DynamicTool({
    name: "web_search",
    description: "Search the web for current information. Input is a search query string.",
    func: async (query: string) => {
      // In a real app, call a search API here.
      return `Search results for "${query}": [Result 1, Result 2, Result 3]`;
    },
  }),
];

const prompt = ChatPromptTemplate.fromMessages([
  ["system", "You are a helpful assistant with access to web search."],
  ["human", "{input}"],
  new MessagesPlaceholder("agent_scratchpad"),
]);

const agent = await createOpenAIFunctionsAgent({ llm, tools, prompt });
const executor = new AgentExecutor({ agent, tools });

const result = await executor.invoke({ input: "What is the latest version of Node.js?" });
console.log(result.output);
```

## After (With Pearity)

The same application with Pearity tracing added using a LangChain callback handler. Every added line is marked with `// <- ADDED`.

```typescript
import { ChatOpenAI } from "@langchain/openai";
import { AgentExecutor, createOpenAIFunctionsAgent } from "langchain/agents";
import { DynamicTool } from "@langchain/core/tools";
import { ChatPromptTemplate, MessagesPlaceholder } from "@langchain/core/prompts";
import { BaseCallbackHandler } from "@langchain/core/callbacks/base"; // <- ADDED
import type { LLMResult } from "@langchain/core/outputs";             // <- ADDED
import { RunContext } from 'pearity';                                 // <- ADDED

// <- ADDED: Callback handler that records each LLM call into a RunContext.
class PearityCallbackHandler extends BaseCallbackHandler {           // <- ADDED
  name = "PearityCallbackHandler";                                   // <- ADDED
  private ctx: RunContext;                                           // <- ADDED
  private llmStarts: Map<string, { request: unknown; startedAt: number }> = new Map(); // <- ADDED

  constructor(ctx: RunContext) {                                      // <- ADDED
    super();                                                          // <- ADDED
    this.ctx = ctx;                                                   // <- ADDED
  }                                                                  // <- ADDED

  // Called when a LangChain LLM call begins.
  async handleLLMStart(                                              // <- ADDED
    llm: { id: string[] },                                           // <- ADDED
    prompts: string[],                                               // <- ADDED
    runId: string,                                                   // <- ADDED
  ): Promise<void> {                                                 // <- ADDED
    this.llmStarts.set(runId, {                                      // <- ADDED
      request: { llm_id: llm.id, prompts },                          // <- ADDED
      startedAt: Date.now(),                                         // <- ADDED
    });                                                              // <- ADDED
  }                                                                  // <- ADDED

  // Called when a LangChain LLM call completes.
  async handleLLMEnd(result: LLMResult, runId: string): Promise<void> { // <- ADDED
    const start = this.llmStarts.get(runId);                         // <- ADDED
    if (!start) return;                                              // <- ADDED
    this.llmStarts.delete(runId);                                    // <- ADDED

    // Extract token usage from the LangChain LLMResult.
    const generation = result.generations[0]?.[0];                   // <- ADDED
    const llmOutput = result.llmOutput ?? {};                        // <- ADDED
    const usage = (llmOutput as Record<string, unknown>)["tokenUsage"] as  // <- ADDED
      { promptTokens?: number; completionTokens?: number } | undefined;    // <- ADDED

    this.ctx.recordModelCall({                                        // <- ADDED
      preset: "fast",                                                 // <- ADDED
      request: start.request,                                         // <- ADDED
      response: result,                                               // <- ADDED
      provider: "openai",                                             // <- ADDED
      modelId: "gpt-4o-mini",                                         // <- ADDED
      promptTokens: usage?.promptTokens ?? 0,                         // <- ADDED
      completionTokens: usage?.completionTokens ?? 0,                 // <- ADDED
      costUsd: ((usage?.promptTokens ?? 0) + (usage?.completionTokens ?? 0)) * 0.00000015, // <- ADDED
    });                                                               // <- ADDED
  }                                                                  // <- ADDED

  // Called when a tool call completes.
  async handleToolEnd(output: string, runId: string, parentRunId?: string, tags?: string[], kwargs?: Record<string, unknown>): Promise<void> { // <- ADDED
    const toolName = (kwargs?.["name"] as string | undefined) ?? "unknown_tool"; // <- ADDED
    this.ctx.recordToolCall({                                          // <- ADDED
      name: toolName,                                                  // <- ADDED
      request: (kwargs?.["input"] as unknown) ?? {},                   // <- ADDED
      response: { output },                                            // <- ADDED
      durationMs: 0,                                                   // <- ADDED
    });                                                               // <- ADDED
  }                                                                  // <- ADDED
}                                                                    // <- ADDED

// <- ADDED: Create the run context before executing the agent.
const ctx = new RunContext({                                          // <- ADDED
  inputs: { input: "What is the latest version of Node.js?" },       // <- ADDED
  config: { name: "langchain-search-agent" },                        // <- ADDED
  branch: "main",                                                    // <- ADDED
});                                                                  // <- ADDED

// <- ADDED: Instantiate the callback handler with the context.
const pearityHandler = new PearityCallbackHandler(ctx);              // <- ADDED

const llm = new ChatOpenAI({
  model: "gpt-4o-mini",
  temperature: 0,
  openAIApiKey: process.env.OPENAI_API_KEY,
  callbacks: [pearityHandler],  // <- ADDED: attach the callback handler
});

const tools = [
  new DynamicTool({
    name: "web_search",
    description: "Search the web for current information. Input is a search query string.",
    func: async (query: string) => {
      return `Search results for "${query}": [Result 1, Result 2, Result 3]`;
    },
  }),
];

const prompt = ChatPromptTemplate.fromMessages([
  ["system", "You are a helpful assistant with access to web search."],
  ["human", "{input}"],
  new MessagesPlaceholder("agent_scratchpad"),
]);

const agent = await createOpenAIFunctionsAgent({ llm, tools, prompt });
const executor = new AgentExecutor({ agent, tools, callbacks: [pearityHandler] }); // <- CHANGED: added callbacks

const result = await executor.invoke({ input: "What is the latest version of Node.js?" });
console.log(result.output);

await ctx.finalize(); // <- ADDED: Persist the run after execution completes.
```

## What Changed

- **Two imports added:** `BaseCallbackHandler` from `@langchain/core/callbacks/base`, `LLMResult` from `@langchain/core/outputs`, and `RunContext` from `pearity`.
- **`PearityCallbackHandler` class added:** A `BaseCallbackHandler` subclass that intercepts `handleLLMStart`, `handleLLMEnd`, and `handleToolEnd` events, recording each into the `RunContext`.
- **`RunContext` created** before the agent runs, with `inputs` matching the agent's input.
- **`callbacks: [pearityHandler]` added** to both `ChatOpenAI` and `AgentExecutor` to ensure the handler is called for all LLM and tool events.
- **`ctx.finalize()` called** after `executor.invoke()` returns.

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
▼ run abc1234f  langchain-search-agent  main
  ├── model_call: "fast" [gpt-4o-mini] (0.8s, 52pt+28ct)
  ├── tool_call:  "web_search"
  └── model_call: "fast" [gpt-4o-mini] (0.6s, 81pt+34ct)
```

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| `handleLLMEnd` is not called | Callback handler not attached to both `ChatOpenAI` and `AgentExecutor` | Pass `callbacks: [pearityHandler]` to both the `ChatOpenAI` constructor and `AgentExecutor` constructor. |
| Token counts are `0` | `llmOutput.tokenUsage` is undefined | Some LangChain versions place token usage in `result.llmOutput?.tokenUsage`. Log `result.llmOutput` in `handleLLMEnd` to inspect the actual structure for your version. |
| `finalize()` called before all steps recorded | `await ctx.finalize()` placed before `executor.invoke()` | Call `ctx.finalize()` only after `executor.invoke()` resolves. |
| `Error: Cannot find module 'pearity'` | Package not installed | Run `npm install pearity@^0.1` in the project directory. |
