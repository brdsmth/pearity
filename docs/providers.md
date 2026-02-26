# Model Providers

> This page shows how to configure each supported model provider — OpenAI, Anthropic, any OpenAI-compatible HTTP endpoint, and local models — as a preset in `config.toml`, including environment variable setup and how to switch providers without changing application code.

<!-- LLM-IMPORTANT: Provider credentials are always set via environment variables, never in config.toml. The preset in config.toml references the provider by name; the SDK resolves credentials from the environment at runtime. -->

## How Providers Work in Pearity

Pearity separates provider configuration from application code using **model presets**. A preset in `config.toml` names a provider and model. Application code references only the preset name. To switch providers, you update `config.toml` and set the new environment variable — no application code changes required.

The full data flow:

```
Application code               config.toml               Environment
─────────────────              ───────────────           ────────────────
run.record_model_call(  ──→    [presets.fast]     ──→    OPENAI_API_KEY
  preset="fast",               provider="openai"
  ...                          model_id="gpt-4o-mini"
)
```

---

## OpenAI

**Environment variable:** `OPENAI_API_KEY`

Set the API key in your shell before running your agent:

```bash
export OPENAI_API_KEY="sk-your-openai-api-key-here"
```

Add an OpenAI preset to `.pearity/config.toml`:

```toml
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

Use the preset in your application code. The `provider` and `model_id` arguments to `record_model_call` are informational; the preset name determines which config is active.

```python
import pearity
import openai

pearity.instrument()  # Auto-captures all openai calls

client = openai.OpenAI()  # Reads OPENAI_API_KEY from environment

with pearity.run_context(
    inputs={"query": "Summarize the history of the internet"},
    config={"name": "research-agent"},
    branch="main",
) as run:
    response = client.chat.completions.create(
        model="gpt-4o-mini",
        messages=[
            {"role": "system", "content": "You are a concise research assistant."},
            {"role": "user", "content": "Summarize the history of the internet"},
        ],
        temperature=0.3,
        max_tokens=1000,
    )
    # instrument() captured this call automatically.
    # Optionally add a tag:
    run.add_tag("openai")

print(response.choices[0].message.content)
```

Available OpenAI model IDs (as of the documentation date):

| Model ID | Notes |
|----------|-------|
| `gpt-4o` | Flagship model, highest quality |
| `gpt-4o-mini` | Fast and cost-efficient |
| `o1` | Reasoning model |
| `o1-mini` | Reasoning model, smaller |

---

## Anthropic

**Environment variable:** `ANTHROPIC_API_KEY`

Set the API key in your shell before running your agent:

```bash
export ANTHROPIC_API_KEY="sk-ant-your-anthropic-api-key-here"
```

Add an Anthropic preset to `.pearity/config.toml`:

```toml
[presets.claude-fast]
provider = "anthropic"
model_id = "claude-haiku-3-5"
temperature = 0.3
max_tokens = 1000

[presets.claude-quality]
provider = "anthropic"
model_id = "claude-sonnet-4-5"
temperature = 0.1
max_tokens = 4000
```

Use the preset in application code with manual recording (or with `pearity.instrument()` which also patches the Anthropic client):

```python
import pearity
import anthropic

pearity.instrument()  # Auto-captures all anthropic calls

client = anthropic.Anthropic()  # Reads ANTHROPIC_API_KEY from environment

with pearity.run_context(
    inputs={"query": "Explain transformer architecture"},
    config={"name": "ml-explainer"},
    branch="main",
) as run:
    message = client.messages.create(
        model="claude-haiku-3-5",
        max_tokens=1000,
        messages=[
            {"role": "user", "content": "Explain transformer architecture in two paragraphs"}
        ],
    )
    # instrument() captured this call automatically.
    run.add_tag("anthropic")

print(message.content[0].text)
```

Available Anthropic model IDs (as of the documentation date):

| Model ID | Notes |
|----------|-------|
| `claude-opus-4-6` | Most capable |
| `claude-sonnet-4-6` | Balanced performance and speed |
| `claude-haiku-3-5` | Fastest and most cost-efficient |

---

## HTTP-Compatible Endpoints (Any OpenAI-Compatible API)

Many providers and self-hosted deployments expose an OpenAI-compatible REST API. Configure these using the `openai-compatible` provider type and provide a `base_url` in the preset.

**Environment variable:** `OPENAI_COMPATIBLE_API_KEY` (or set it per-preset — see below)

Add an OpenAI-compatible preset to `.pearity/config.toml`:

```toml
[presets.together-llama]
provider = "openai-compatible"
model_id = "meta-llama/Llama-3.2-90B-Vision-Instruct-Turbo"
temperature = 0.3
max_tokens = 1000

[presets.groq-fast]
provider = "openai-compatible"
model_id = "llama-3.1-8b-instant"
temperature = 0.3
max_tokens = 1000
```

In application code, pass the `base_url` when creating the OpenAI client to point to the compatible endpoint:

```python
import pearity
import openai

pearity.instrument()

# Together AI (OpenAI-compatible)
together_client = openai.OpenAI(
    api_key="your-together-api-key",
    base_url="https://api.together.xyz/v1",
)

with pearity.run_context(
    inputs={"query": "Write a haiku about machine learning"},
    config={"name": "haiku-agent"},
    branch="main",
) as run:
    response = together_client.chat.completions.create(
        model="meta-llama/Llama-3.2-90B-Vision-Instruct-Turbo",
        messages=[{"role": "user", "content": "Write a haiku about machine learning"}],
        temperature=0.3,
        max_tokens=100,
    )
    run.add_tag("together-ai")

print(response.choices[0].message.content)
```

Groq example using the same pattern:

```python
import pearity
import openai

pearity.instrument()

groq_client = openai.OpenAI(
    api_key="your-groq-api-key",
    base_url="https://api.groq.com/openai/v1",
)

with pearity.run_context(
    inputs={"query": "What is the capital of Japan?"},
    config={"name": "qa-agent"},
    branch="main",
) as run:
    response = groq_client.chat.completions.create(
        model="llama-3.1-8b-instant",
        messages=[{"role": "user", "content": "What is the capital of Japan?"}],
        temperature=0.3,
        max_tokens=50,
    )
    run.add_tag("groq")

print(response.choices[0].message.content)
```

---

## Local Models (Ollama / localhost)

Run models locally using Ollama or any other local inference server that exposes an OpenAI-compatible API. No API key is required.

**Setup:** Install Ollama from [ollama.com](https://ollama.com) and pull a model:

```bash
ollama pull llama3.2
ollama serve
```

Ollama runs at `http://localhost:11434` by default.

Add a local preset to `.pearity/config.toml`:

```toml
[presets.local]
provider = "local"
model_id = "llama3.2"
temperature = 0.3
max_tokens = 1000

[presets.local-quality]
provider = "local"
model_id = "llama3.1:70b"
temperature = 0.1
max_tokens = 4000
```

In application code, point the OpenAI client to the local Ollama endpoint:

```python
import pearity
import openai

pearity.instrument()

# No API key needed for local models
local_client = openai.OpenAI(
    api_key="ollama",  # Ollama requires a non-empty string; value is ignored
    base_url="http://localhost:11434/v1",
)

with pearity.run_context(
    inputs={"query": "What is Rust's ownership model?"},
    config={"name": "code-assistant"},
    branch="main",
) as run:
    response = local_client.chat.completions.create(
        model="llama3.2",
        messages=[
            {"role": "system", "content": "You are a helpful programming assistant."},
            {"role": "user", "content": "What is Rust's ownership model?"},
        ],
        temperature=0.3,
        max_tokens=500,
    )
    run.add_tag("local")

print(response.choices[0].message.content)
```

Verify the local model run was captured:

```bash
pearity log -n 1
```

```
abc1234f  main  just now  1 step  $0.000000  [local]
```

Cost is `$0.000000` for local models because there is no API billing.

---

## Switching Providers Without Changing Application Code

The key benefit of model presets is that switching providers requires only a `config.toml` edit and a new environment variable. The application code that calls `record_model_call(preset="fast", ...)` does not change.

**Before:** `fast` preset targets OpenAI

```toml
[presets.fast]
provider = "openai"
model_id = "gpt-4o-mini"
temperature = 0.3
max_tokens = 1000
```

```bash
export OPENAI_API_KEY="sk-..."
```

**After:** `fast` preset targets Anthropic. No application code changes.

```toml
[presets.fast]
provider = "anthropic"
model_id = "claude-haiku-3-5"
temperature = 0.3
max_tokens = 1000
```

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
```

Run the same application code and diff the results:

```bash
python my_agent.py
pearity log -n 2
```

```
def5678a  main  just now   1 step  $0.000004  []
abc1234f  main  2 min ago  1 step  $0.000006  []
```

```bash
pearity diff abc1234f def5678a
```

```
diff abc1234f → def5678a

  steps:
    [0] model_call "fast"
        provider:           openai → anthropic
        model_id:           gpt-4o-mini → claude-haiku-3-5
        prompt_tokens:      28 → 31
        cost_usd:           0.000006 → 0.000004
        response.content:   "The answer is Paris."
                          → "Paris is the capital of France."
```

---

## Provider Summary

| Provider | config.toml value | Environment Variable | Notes |
|----------|-------------------|----------------------|-------|
| OpenAI | `"openai"` | `OPENAI_API_KEY` | Requires `openai` Python package |
| Anthropic | `"anthropic"` | `ANTHROPIC_API_KEY` | Requires `anthropic` Python package |
| OpenAI-compatible | `"openai-compatible"` | Provider-specific key | Requires `openai` Python package; set `base_url` on the client |
| Local (Ollama) | `"local"` | None required | Requires running local inference server |
