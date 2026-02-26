# Pearity Python SDK

> Complete reference for the Pearity Python SDK, covering every function, parameter, and return value with complete runnable examples for context manager usage, the trace decorator, auto-instrumentation, and multi-model pipelines.

<!-- LLM-IMPORTANT: Use exact function signatures shown here. Do not invent parameters. The SDK is at pearity>=0.1,<1.0. -->

## Installation

```bash
pip install "pearity>=0.1,<1.0"
```

Verify:

```bash
python -c "import pearity; print(pearity.__version__)"
```

```
0.1.0
```

## Setup

Before using the SDK, initialize a Pearity project in your repository root. Run this once per project.

```bash
pearity init --name my-agent
```

```
Created .pearity/ in /home/user/my-agent
```

Import the library in your Python code:

```python
import pearity
```

No additional initialization call is needed. The SDK reads configuration from `.pearity/config.toml` automatically when `run_context` or `trace` is first called.

---

## Core API

### pearity.run_context()

Opens a context manager that captures a single Run. All steps recorded inside the `with` block are attached to this run. The run is finalized and written to `.pearity/` when the `with` block exits, even if an exception is raised.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| inputs | dict | No | `{}` | Arbitrary JSON-serializable dict representing the run's inputs. Included in the content hash. |
| config | dict | No | `{"name": "sdk-run"}` | Arbitrary JSON-serializable dict representing the run's configuration. Included in the content hash. |
| branch | str | No | auto-detected from git | Branch name to record this run on. Auto-detected from the active git branch if not specified. |

**Returns:** A context manager that yields a `RunContext` object.

**Example:**

```python
import pearity

with pearity.run_context(
    inputs={"query": "What is photosynthesis?"},
    config={"name": "biology-agent"},
    branch="main",
) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "What is photosynthesis?"}]},
        response={
            "choices": [
                {
                    "message": {
                        "role": "assistant",
                        "content": "Photosynthesis is the process by which plants convert "
                                   "sunlight into glucose using carbon dioxide and water.",
                    }
                }
            ]
        },
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=10,
        completion_tokens=22,
        cost_usd=0.000014,
    )
```

---

### RunContext.record_model_call()

Records a single model call as a Step within the current run. Call this once per LLM request-response pair.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| preset | str | Yes | — | Name of the model preset as defined in `config.toml`. References the `[presets.<name>]` section. |
| request | any | Yes | — | The full request payload sent to the model. Must be JSON-serializable. |
| response | any | Yes | — | The full response payload received from the model. Must be JSON-serializable. |
| provider | str | No | `""` | Provider name, for example `"openai"` or `"anthropic"`. Used for display and analytics only. |
| model_id | str | No | `""` | Exact model identifier, for example `"gpt-4o-mini"` or `"claude-haiku-3-5"`. Used for display and analytics only. |
| fingerprint | str | No | `""` | Optional model fingerprint returned by some providers for reproducibility. |
| prompt_tokens | int | No | `0` | Number of prompt tokens consumed. Used for cost tracking. |
| completion_tokens | int | No | `0` | Number of completion tokens generated. Used for cost tracking. |
| cost_usd | float | No | `0.0` | Actual cost in USD for this call. |

**Returns:** `None`

**Example:**

```python
import pearity

with pearity.run_context(
    inputs={"query": "Explain black holes"},
    config={"name": "science-explainer"},
) as run:
    run.record_model_call(
        preset="quality",
        request={
            "model": "gpt-4o",
            "messages": [
                {"role": "system", "content": "You explain complex topics simply."},
                {"role": "user", "content": "Explain black holes"},
            ],
            "temperature": 0.1,
        },
        response={
            "choices": [
                {
                    "message": {
                        "role": "assistant",
                        "content": "A black hole is a region of space where gravity is so "
                                   "strong that nothing, not even light, can escape.",
                    }
                }
            ]
        },
        provider="openai",
        model_id="gpt-4o",
        fingerprint="fp_abc123",
        prompt_tokens=32,
        completion_tokens=28,
        cost_usd=0.00060,
    )
```

---

### RunContext.record_tool_call()

Records a single tool invocation as a Step within the current run. Use this for any external function call — web search, database query, calculator, code execution, or any other tool.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| name | str | Yes | — | Tool name, for example `"web_search"` or `"python_repl"`. Used in the step tree display. |
| request | any | Yes | — | The input passed to the tool. Must be JSON-serializable. |
| response | any | Yes | — | The output returned by the tool. Must be JSON-serializable. |
| duration_ms | float | No | `0.0` | Wall-clock time the tool call took, in milliseconds. |

**Returns:** `None`

**Example:**

```python
import time
import pearity

with pearity.run_context(
    inputs={"query": "Current population of Tokyo"},
    config={"name": "research-agent"},
) as run:
    start = time.monotonic()
    # (In real code, this would call an actual search API)
    search_response = {
        "results": [
            {
                "title": "Tokyo Population 2024",
                "snippet": "Tokyo's population is approximately 13.96 million.",
                "url": "https://example.com/tokyo-population",
            }
        ]
    }
    duration = (time.monotonic() - start) * 1000

    run.record_tool_call(
        name="web_search",
        request={"query": "Current population of Tokyo", "num_results": 3},
        response=search_response,
        duration_ms=duration,
    )
```

---

### RunContext.record_computation()

Records an arbitrary computation as a Step within the current run. Use this for post-processing steps, data transformations, scoring, ranking, filtering, or any operation that is not a model call or tool call.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| description | str | Yes | — | Human-readable label for this computation. Shown in the step tree. |
| input | any | No | `None` | The input data for this computation. Does not need to be JSON-serializable; stored as a repr if not serializable. |
| output | any | No | `None` | The output data from this computation. Same serialization behavior as `input`. |

**Returns:** `None`

**Example:**

```python
import pearity

raw_passages = [
    "Solar capacity doubled in 2024.",
    "Wind energy investment rose 30%.",
    "Battery storage costs fell 15%.",
]

with pearity.run_context(
    inputs={"topic": "renewable energy"},
    config={"name": "summarizer"},
) as run:
    # Filter passages by relevance score
    scored = [(p, len(p.split())) for p in raw_passages]
    top_passages = [p for p, score in scored if score >= 5]

    run.record_computation(
        "relevance-filter",
        input={"passages": raw_passages, "min_word_count": 5},
        output={"filtered_passages": top_passages, "kept": len(top_passages)},
    )
```

---

### RunContext.add_tag()

Attaches an immutable label to the current run. Tags are stored in `.pearity/refs/tags/<tag-name>` and can be used to filter runs with `pearity log --tag <tag>`. Call `add_tag` multiple times to add multiple tags.

**Parameters:**

| Name | Type | Required | Default | Description |
|------|------|----------|---------|-------------|
| tag | str | Yes | — | Tag name to attach to this run. Must be a non-empty string. |

**Returns:** `None`

**Example:**

```python
import pearity

with pearity.run_context(
    inputs={"query": "test input"},
    config={"name": "my-agent"},
) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "test input"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "test output"}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=4,
        completion_tokens=3,
        cost_usd=0.000002,
    )
    run.add_tag("v2.1-candidate")
    run.add_tag("nightly-eval")
```

Filter runs by tag:

```bash
pearity log --tag v2.1-candidate
```

---

### RunContext.finalize()

Explicitly finalizes and writes the run to `.pearity/`. You do not need to call this when using `run_context` as a context manager — it is called automatically on `__exit__`. Call `finalize()` only if you are managing the `RunContext` lifecycle manually outside a `with` block.

**Parameters:** None

**Returns:** `str` — the run ID (SHA-256 hex string)

**Example:**

```python
import pearity

# Manual lifecycle management (not recommended; use `with` instead)
run = pearity.run_context(
    inputs={"query": "manual lifecycle example"},
    config={"name": "my-agent"},
).__enter__()

run.record_model_call(
    preset="fast",
    request={"messages": [{"role": "user", "content": "manual lifecycle example"}]},
    response={"choices": [{"message": {"role": "assistant", "content": "acknowledged"}}]},
    provider="openai",
    model_id="gpt-4o-mini",
    prompt_tokens=5,
    completion_tokens=2,
    cost_usd=0.000002,
)

run_id = run.finalize()
print(f"Run ID: {run_id}")
```

---

### @pearity.trace

A decorator that wraps a function so that every call to it is automatically captured as a Pearity run. The function's arguments become the run's `inputs`, and the return value is recorded. Works on both synchronous and asynchronous functions.

The `@trace` decorator uses `inspect` to capture the function's arguments as a dict. The run's `config` is set to `{"name": "<function_name>"}` automatically. The active run is accessible inside the decorated function via `pearity.get_active_run()`.

**Parameters:** None (the decorator takes the function as its only argument)

**Returns:** The wrapped function with identical signature.

**Synchronous example:**

```python
import pearity

@pearity.trace
def answer_question(question: str, context: str) -> str:
    active_run = pearity.get_active_run()

    # Simulate a model call
    answer = f"Based on the context, the answer to '{question}' is: [answer here]"

    if active_run is not None:
        active_run.record_model_call(
            preset="fast",
            request={
                "messages": [
                    {"role": "system", "content": "Answer based on the provided context."},
                    {"role": "user", "content": question},
                ],
                "context": context,
            },
            response={"choices": [{"message": {"role": "assistant", "content": answer}}]},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=20,
            completion_tokens=15,
            cost_usd=0.000012,
        )

    return answer


result = answer_question(
    question="What is the speed of light?",
    context="Light travels at approximately 299,792,458 metres per second in a vacuum.",
)
print(result)
```

**Asynchronous example:**

```python
import asyncio
import pearity

@pearity.trace
async def fetch_and_summarize(url: str) -> str:
    active_run = pearity.get_active_run()

    # Simulate an async tool call
    fetched_content = f"Content fetched from {url}: [article text here]"

    if active_run is not None:
        active_run.record_tool_call(
            name="http_fetch",
            request={"url": url, "method": "GET"},
            response={"status": 200, "body": fetched_content},
            duration_ms=145.0,
        )

    # Simulate a model call
    summary = f"Summary of {url}: [summary here]"

    if active_run is not None:
        active_run.record_model_call(
            preset="fast",
            request={"messages": [{"role": "user", "content": f"Summarize: {fetched_content}"}]},
            response={"choices": [{"message": {"role": "assistant", "content": summary}}]},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=18,
            completion_tokens=12,
            cost_usd=0.000010,
        )

    return summary


result = asyncio.run(fetch_and_summarize("https://example.com/article"))
print(result)
```

---

### pearity.instrument()

Patches the `openai` and `anthropic` client libraries so that every API call is automatically captured as a model call Step, without any changes to application code. Call `instrument()` once, before creating any OpenAI or Anthropic client instances.

**Parameters:** None

**Returns:** `None`

**Example:**

```python
import pearity
import openai

# Patch OpenAI and Anthropic clients before creating any client instances
pearity.instrument()

client = openai.OpenAI(api_key="sk-...")

with pearity.run_context(
    inputs={"query": "Name three prime numbers"},
    config={"name": "math-agent"},
) as run:
    response = client.chat.completions.create(
        model="gpt-4o-mini",
        messages=[{"role": "user", "content": "Name three prime numbers"}],
    )
    # The model call was automatically recorded by instrument()
    # No manual run.record_model_call() needed

print(response.choices[0].message.content)
```

After running, verify the capture:

```bash
pearity log
```

```
abc1234f  main  just now  1 step  $0.000004  []
```

---

### pearity.get_active_run()

Returns the currently active `RunContext` if one exists, or `None` if called outside a `run_context` block or `@trace`-decorated function. Use this inside helper functions or tools to record steps without passing the run object explicitly.

**Parameters:** None

**Returns:** `RunContext | None`

**Example:**

```python
import pearity


def call_model_and_record(prompt: str) -> str:
    """Helper function that records a model call on the active run if one exists."""
    # Simulate model response
    response_text = f"Response to: {prompt}"

    active_run = pearity.get_active_run()
    if active_run is not None:
        active_run.record_model_call(
            preset="fast",
            request={"messages": [{"role": "user", "content": prompt}]},
            response={"choices": [{"message": {"role": "assistant", "content": response_text}}]},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=len(prompt.split()),
            completion_tokens=len(response_text.split()),
            cost_usd=0.000004,
        )

    return response_text


@pearity.trace
def my_agent(user_message: str) -> str:
    # call_model_and_record has access to the active run via get_active_run()
    first_response = call_model_and_record(user_message)
    second_response = call_model_and_record(f"Refine: {first_response}")
    return second_response


result = my_agent("Explain gravity in one sentence")
print(result)
```

---

## Configuration

### Via config.toml

The SDK reads `.pearity/config.toml` from the project root. Define model presets here so application code references preset names instead of vendor-specific model IDs.

```toml
[project]
name = "my-agent"
version = "0.1.0"

[storage]
backend = "local"
path = ".pearity"
compression = "gzip"
dedup = true

[presets.fast]
provider = "openai"
model_id = "gpt-4o-mini"
temperature = 0.3
max_tokens = 1000

[presets.quality]
provider = "openai"
model_id = "gpt-4o"
temperature = 0.1
max_tokens = 4000
```

### Via Code

You can override configuration values at runtime by passing a `config` dict to `run_context`. This does not modify `config.toml`.

```python
import pearity

# Override the run name at runtime
with pearity.run_context(
    inputs={"query": "test"},
    config={"name": "my-agent", "experiment": "claude-variant"},
    branch="experiment/claude-switch",
) as run:
    run.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "test"}]},
        response={"choices": [{"message": {"role": "assistant", "content": "ok"}}]},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=2,
        completion_tokens=1,
        cost_usd=0.000001,
    )
```

---

## Complete Examples

### Example 1: Basic Agent with Model Call and Tool Call

A complete agent that searches the web and summarizes results. Demonstrates `run_context`, `record_model_call`, `record_tool_call`, `record_computation`, and `add_tag`.

```python
import time
import pearity


def web_search(query: str) -> list[dict]:
    """Simulated web search. Replace with your actual search API call."""
    return [
        {"title": "Renewable Energy Record 2024", "snippet": "Solar installations doubled."},
        {"title": "Wind Power Investment", "snippet": "Investment rose 30% globally."},
    ]


def run_research_agent(query: str) -> str:
    with pearity.run_context(
        inputs={"query": query},
        config={"name": "research-agent", "version": "1.0.0"},
        branch="main",
    ) as run:
        # Step 1: Search for relevant documents
        search_start = time.monotonic()
        results = web_search(query)
        search_duration = (time.monotonic() - search_start) * 1000

        run.record_tool_call(
            name="web_search",
            request={"query": query, "num_results": 5},
            response={"results": results},
            duration_ms=search_duration,
        )

        # Step 2: Summarize the results with a model call
        context = "\n".join(f"- {r['title']}: {r['snippet']}" for r in results)
        summary_prompt = f"Summarize these search results about '{query}':\n{context}"

        # (In real code, call your LLM here)
        summary = f"Recent developments in {query}: solar doubled, wind investment up 30%."

        run.record_model_call(
            preset="quality",
            request={
                "model": "gpt-4o",
                "messages": [
                    {"role": "system", "content": "You are a research summarizer."},
                    {"role": "user", "content": summary_prompt},
                ],
            },
            response={"choices": [{"message": {"role": "assistant", "content": summary}}]},
            provider="openai",
            model_id="gpt-4o",
            prompt_tokens=48,
            completion_tokens=18,
            cost_usd=0.00066,
        )

        # Step 3: Format the final output
        formatted_output = f"Research Summary\n================\n{summary}"
        run.record_computation(
            "format-output",
            input={"summary": summary, "format": "markdown"},
            output=formatted_output,
        )

        run.add_tag("research")
        run.add_tag("production")

    return formatted_output


if __name__ == "__main__":
    result = run_research_agent("renewable energy trends")
    print(result)
```

### Example 2: Multi-Model Pipeline

A pipeline that uses a fast model for an initial draft and a quality model for a final review. Demonstrates switching between presets within a single run.

```python
import pearity


def generate_and_review(topic: str) -> dict[str, str]:
    with pearity.run_context(
        inputs={"topic": topic},
        config={"name": "draft-review-pipeline", "version": "2.0.0"},
        branch="main",
    ) as run:
        # Step 1: Generate a draft with the fast model
        draft_prompt = f"Write a two-sentence summary about: {topic}"
        draft = (
            f"Here is a concise summary of {topic}. "
            "Key developments include significant advances in efficiency and adoption."
        )

        run.record_model_call(
            preset="fast",
            request={
                "model": "gpt-4o-mini",
                "messages": [{"role": "user", "content": draft_prompt}],
                "temperature": 0.3,
            },
            response={"choices": [{"message": {"role": "assistant", "content": draft}}]},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=16,
            completion_tokens=22,
            cost_usd=0.000018,
        )

        # Step 2: Review and refine with the quality model
        review_prompt = (
            f"Review and improve this summary for accuracy and clarity:\n\n{draft}"
        )
        refined = (
            f"This is an improved summary of {topic} with better clarity and precision. "
            "Recent data shows significant efficiency gains and record-setting adoption rates."
        )

        run.record_model_call(
            preset="quality",
            request={
                "model": "gpt-4o",
                "messages": [
                    {"role": "system", "content": "You are a professional editor."},
                    {"role": "user", "content": review_prompt},
                ],
                "temperature": 0.1,
            },
            response={"choices": [{"message": {"role": "assistant", "content": refined}}]},
            provider="openai",
            model_id="gpt-4o",
            prompt_tokens=36,
            completion_tokens=28,
            cost_usd=0.00064,
        )

        # Step 3: Score the improvement
        draft_word_count = len(draft.split())
        refined_word_count = len(refined.split())
        improvement_score = min(1.0, refined_word_count / max(draft_word_count, 1))

        run.record_computation(
            "improvement-scoring",
            input={"draft": draft, "refined": refined},
            output={
                "draft_words": draft_word_count,
                "refined_words": refined_word_count,
                "improvement_score": improvement_score,
            },
        )

        run.add_tag("draft-review")

    return {"draft": draft, "refined": refined, "score": improvement_score}


if __name__ == "__main__":
    results = generate_and_review("quantum computing breakthroughs")
    print("Draft:", results["draft"])
    print("Refined:", results["refined"])
    print(f"Improvement score: {results['score']:.2f}")
```

### Example 3: Auto-Instrumentation with OpenAI

Use `pearity.instrument()` to capture all OpenAI calls without modifying the model call code. This is the recommended approach when adding Pearity to an existing application.

```python
import pearity
import openai

# Call instrument() once, before creating any OpenAI client instances.
# This patches the openai library to automatically capture every API call.
pearity.instrument()

client = openai.OpenAI(api_key="sk-your-api-key-here")


def answer_with_context(question: str, context: str) -> str:
    with pearity.run_context(
        inputs={"question": question, "context": context},
        config={"name": "qa-agent"},
        branch="main",
    ) as run:
        # This openai call is automatically captured by instrument().
        # No manual record_model_call() needed.
        response = client.chat.completions.create(
            model="gpt-4o-mini",
            messages=[
                {
                    "role": "system",
                    "content": "Answer the question based only on the provided context.",
                },
                {"role": "user", "content": f"Context: {context}\n\nQuestion: {question}"},
            ],
        )

        answer = response.choices[0].message.content
        run.add_tag("qa")

    return answer


if __name__ == "__main__":
    answer = answer_with_context(
        question="What is the speed of light?",
        context="Light travels at 299,792,458 metres per second in a vacuum.",
    )
    print("Answer:", answer)

    # Verify capture
    import subprocess
    result = subprocess.run(["pearity", "log", "-n", "1"], capture_output=True, text=True)
    print(result.stdout)
```

---

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| `FileNotFoundError: .pearity/config.toml not found` | `pearity init` has not been run in this directory or any parent directory | Run `pearity init --name <your-project-name>` in your project root |
| `KeyError: preset 'fast' is not defined` | The preset name passed to `record_model_call` does not exist in `config.toml` | Add a `[presets.fast]` section to `.pearity/config.toml`, or change the preset name to match an existing one |
| `run_context` exits without writing a run file | An exception was raised inside the `with` block and swallowed silently | The run is still written on exception. Check `.pearity/runs/` for the file. If nothing is there, the exception occurred before any step was recorded — check for import errors |
| `get_active_run()` returns `None` inside a helper function | The helper is being called outside a `run_context` block or `@trace` decorated function | Wrap the call site in `run_context`, or use `@pearity.trace` on the top-level function |
| `instrument()` is not capturing model calls | `instrument()` was called after the OpenAI or Anthropic client was instantiated | Move `pearity.instrument()` to the top of your file, before any `import openai` or `openai.OpenAI()` calls |
| Run ID changes between identical runs | The `inputs` or `config` dict contains non-deterministic values (timestamps, UUIDs, random numbers) | Remove non-deterministic values from `inputs` and `config`. If you need them, record them as a `record_computation` step instead |
| Large payload causes `record_model_call` to be slow | Request or response payload exceeds 4096 bytes and is being gzip-compressed and written to `.pearity/objects/` | This is expected behavior. The first call is slow; subsequent calls with the same payload hash are instant due to deduplication |
