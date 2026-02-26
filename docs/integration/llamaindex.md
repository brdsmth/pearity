# Pearity + LlamaIndex Integration

> How to add Pearity tracing to an existing LlamaIndex application by wrapping query engine calls and using LlamaIndex event hooks to capture model call details.

<!-- LLM-IMPORTANT: LlamaIndex TS does not expose raw OpenAI request/response objects by default. Wrap query_engine.query() calls with RunContext, and use a custom LLM wrapper or event instrumentation to capture model call details. The simplest pattern is to record one model_call step around the entire query() call and one computation step for the retrieved context. -->

## Before (Without Pearity)

A typical LlamaIndex application that indexes documents and answers queries:

```typescript
import { Document, VectorStoreIndex, OpenAI, Settings } from "llamaindex";

// Configure the LLM globally.
Settings.llm = new OpenAI({
  model: "gpt-4o-mini",
  apiKey: process.env.OPENAI_API_KEY,
});

async function buildAndQuery(documents: string[], userQuery: string): Promise<string> {
  // Build the index from documents.
  const docs = documents.map((text) => new Document({ text }));
  const index = await VectorStoreIndex.fromDocuments(docs);

  // Create a query engine and answer the question.
  const queryEngine = index.asQueryEngine();
  const response = await queryEngine.query({ query: userQuery });

  return response.toString();
}

const answer = await buildAndQuery(
  [
    "LlamaIndex is a data framework for LLM applications.",
    "It supports indexing, retrieval, and synthesis over custom data.",
    "LlamaIndex works with OpenAI, Anthropic, and local models.",
  ],
  "What does LlamaIndex support?",
);
console.log(answer);
```

## After (With Pearity)

The same application with Pearity tracing added using a custom LLM wrapper that intercepts calls. Every added line is marked with `// <- ADDED`.

```typescript
import { Document, VectorStoreIndex, OpenAI, Settings, BaseCallbackManager } from "llamaindex"; // <- CHANGED: added BaseCallbackManager
import { RunContext } from 'pearity'; // <- ADDED
import OpenAISDK from 'openai';       // <- ADDED: used directly to capture raw request/response

// <- ADDED: Subclass OpenAI to intercept completions and record them.
class TracedOpenAI extends OpenAI {                                  // <- ADDED
  private ctx: RunContext;                                           // <- ADDED
  private rawClient: OpenAISDK;                                      // <- ADDED

  constructor(ctx: RunContext, options: ConstructorParameters<typeof OpenAI>[0]) { // <- ADDED
    super(options);                                                  // <- ADDED
    this.ctx = ctx;                                                  // <- ADDED
    this.rawClient = new OpenAISDK({ apiKey: options.apiKey });      // <- ADDED
  }                                                                  // <- ADDED

  // Override the chat method to record the call.
  async chat(params: Parameters<OpenAI["chat"]>[0]): ReturnType<OpenAI["chat"]> { // <- ADDED
    const request = {                                                // <- ADDED
      model: this.model,                                            // <- ADDED
      messages: params.messages,                                    // <- ADDED
      temperature: this.temperature,                                // <- ADDED
    };                                                              // <- ADDED

    const rawResponse = await this.rawClient.chat.completions.create({ // <- ADDED
      model: this.model,                                            // <- ADDED
      messages: params.messages as OpenAISDK.ChatCompletionMessageParam[], // <- ADDED
      temperature: this.temperature ?? 0,                           // <- ADDED
    });                                                             // <- ADDED

    this.ctx.recordModelCall({                                      // <- ADDED
      preset: "fast",                                               // <- ADDED
      request,                                                      // <- ADDED
      response: rawResponse,                                        // <- ADDED
      provider: "openai",                                           // <- ADDED
      modelId: this.model,                                          // <- ADDED
      promptTokens: rawResponse.usage?.prompt_tokens ?? 0,          // <- ADDED
      completionTokens: rawResponse.usage?.completion_tokens ?? 0,  // <- ADDED
      costUsd: (rawResponse.usage?.total_tokens ?? 0) * 0.00000015, // <- ADDED
    });                                                             // <- ADDED

    // Return in LlamaIndex's expected format.
    return super.chat(params);                                      // <- ADDED
  }                                                                 // <- ADDED
}                                                                   // <- ADDED

async function buildAndQuery(documents: string[], userQuery: string): Promise<string> {
  // <- ADDED: Create a run context for this query execution.
  const ctx = new RunContext({                           // <- ADDED
    inputs: { query: userQuery, doc_count: documents.length }, // <- ADDED
    config: { name: "llamaindex-qa-agent" },            // <- ADDED
    branch: "main",                                     // <- ADDED
  });                                                   // <- ADDED

  // <- CHANGED: Use TracedOpenAI instead of OpenAI so calls are recorded.
  Settings.llm = new TracedOpenAI(ctx, {               // <- CHANGED
    model: "gpt-4o-mini",
    apiKey: process.env.OPENAI_API_KEY,
  });

  // Build the index from documents.
  const docs = documents.map((text) => new Document({ text }));
  const index = await VectorStoreIndex.fromDocuments(docs);

  // <- ADDED: Record the retrieval step as a computation.
  const retrievalStart = Date.now();                    // <- ADDED
  const queryEngine = index.asQueryEngine();

  // Retrieve nodes separately so we can record what was retrieved.
  const retriever = index.asRetriever({ similarityTopK: 3 }); // <- ADDED
  const retrievedNodes = await retriever.retrieve({ query: userQuery }); // <- ADDED
  const retrievedTexts = retrievedNodes.map(n => n.node.getText()); // <- ADDED

  ctx.recordComputation(                                // <- ADDED
    "vector-retrieval",                                 // <- ADDED
    { query: userQuery, top_k: 3 },                    // <- ADDED
    { retrieved_chunks: retrievedTexts },              // <- ADDED
  );                                                    // <- ADDED

  // Answer the question using the full query engine.
  const response = await queryEngine.query({ query: userQuery });
  const answer = response.toString();

  await ctx.finalize(); // <- ADDED: Persist the run.
  return answer;
}

const answer = await buildAndQuery(
  [
    "LlamaIndex is a data framework for LLM applications.",
    "It supports indexing, retrieval, and synthesis over custom data.",
    "LlamaIndex works with OpenAI, Anthropic, and local models.",
  ],
  "What does LlamaIndex support?",
);
console.log(answer);
```

## What Changed

- **Two imports added:** `RunContext` from `pearity` and `OpenAI` from `openai` (the raw SDK).
- **`TracedOpenAI` class added:** Overrides the `chat` method to make a parallel call through the raw OpenAI SDK client, record it with `recordModelCall`, then delegate to the parent `super.chat()` for LlamaIndex's internal handling.
- **`RunContext` created** before querying, with `inputs` capturing the query and document count.
- **`Settings.llm` changed** from `new OpenAI(...)` to `new TracedOpenAI(ctx, ...)`.
- **Retrieval step recorded** as a `recordComputation` to capture what context was retrieved.
- **`ctx.finalize()` called** after the query engine returns.

## Verifying It Works

```bash
npx pearity log
```

```
abc1234f  main  just now  2 steps  $0.000031  []
```

```bash
npx pearity show abc1234f --steps
```

```
▼ run abc1234f  llamaindex-qa-agent  main
  ├── computation: "vector-retrieval"
  └── model_call:  "fast" [gpt-4o-mini] (0.9s, 98pt+41ct)
```

## Simpler Pattern: Wrap the Entire Query Call

If you do not need per-step detail inside LlamaIndex's pipeline, the simplest integration is to wrap the entire `query()` call as a single step:

```typescript
import { Document, VectorStoreIndex, OpenAI, Settings } from "llamaindex";
import { RunContext } from 'pearity';

Settings.llm = new OpenAI({
  model: "gpt-4o-mini",
  apiKey: process.env.OPENAI_API_KEY,
});

async function buildAndQuery(documents: string[], userQuery: string): Promise<string> {
  const ctx = new RunContext({
    inputs: { query: userQuery, doc_count: documents.length },
    config: { name: "llamaindex-qa-agent" },
    branch: "main",
  });

  const docs = documents.map((text) => new Document({ text }));
  const index = await VectorStoreIndex.fromDocuments(docs);
  const queryEngine = index.asQueryEngine();

  const queryStart = Date.now();
  const response = await queryEngine.query({ query: userQuery });
  const answer = response.toString();

  // Record the entire query as a single computation step.
  ctx.recordComputation(
    "llamaindex-query",
    { query: userQuery },
    { answer },
  );

  await ctx.finalize();
  return answer;
}

const result = await buildAndQuery(
  ["LlamaIndex is a data framework for LLM applications."],
  "What is LlamaIndex?",
);
console.log(result);
```

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| `TracedOpenAI.chat` is never called | LlamaIndex uses a cached LLM instance or a different code path | Verify `Settings.llm` is set to the `TracedOpenAI` instance before any LlamaIndex objects are constructed. |
| Token counts are `0` | The raw OpenAI call and LlamaIndex's internal call are duplicated | In the `TracedOpenAI` approach, the model is called twice. Set the `TracedOpenAI` to return the raw response directly or use a mock for the LlamaIndex call. For production, use the simpler single-computation-step pattern instead. |
| `ctx.finalize()` called before query completes | `finalize()` placed before `await queryEngine.query()` | Ensure `finalize()` is called only after the query resolves. |
| `Error: Cannot find module 'pearity'` | Package not installed | Run `npm install pearity@^0.1` in the project directory. |
