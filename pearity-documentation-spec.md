# Pearity — Public Documentation Specification

## For: Coding Agent / Implementer

**Version:** 0.1.0-draft
**Parent document:** Pearity Implementation Specification
**Purpose:** Spec for Pearity's public-facing docs, optimized so LLMs (Claude, GPT, Copilot, Cursor, etc.) can read them and correctly integrate Pearity into user projects.

---

## 1. Why This Matters

Most developers integrating Pearity won't read docs — their LLM will. The coding agent gets pasted a link, a README, or a docs page, and has to figure out how to instrument an app in one shot. If the docs are ambiguous, verbose, or structured for human browsing rather than machine parsing, the LLM will hallucinate API calls, invent config keys, or silently skip required steps.

**Goal:** A developer types "add Pearity tracing to my agent" into their coding assistant, the assistant reads our docs, and the generated code works on the first run.

---

## 2. Design Principles

### 2.1 Copy-Paste Correctness

Every code example must be complete, runnable, and correct. No pseudocode, no `...` elision in critical paths, no "you'll also need to configure X" buried three pages away. If an example requires imports, show them. If it requires config, show the config.

### 2.2 Flat Over Deep

LLMs perform worse with deeply nested doc hierarchies. They lose context navigating from a "Getting Started" page to an "API Reference" page to a "Configuration" page to assemble a working integration. Minimize the number of pages a reader needs to combine to accomplish a task.

### 2.3 Machine-Readable Structure

Use consistent, predictable document structure so LLMs can pattern-match:

- Every page starts with a one-sentence summary of what it covers.
- Every API/function/config option follows the same template.
- Code blocks are always annotated with language and context.
- Required vs. optional is always explicit.

### 2.4 llms.txt Compliance

Provide a `/llms.txt` file at the docs root following the emerging `llms.txt` convention. This gives LLMs a single entry point to understand the entire project.

### 2.5 No Ambiguity in Defaults

Every config option, parameter, and behavior documents its default. LLMs generate wrong code when defaults are implied but not stated.

---

## 3. Documentation Architecture

### 3.1 File Layout

```
docs/
├── llms.txt                        # LLM entry point (see §4)
├── llms-full.txt                   # Complete docs in single file for context windows (see §4)
├── index.md                        # Human landing page
├── quickstart.md                   # Zero to first captured run in <5 minutes
├── concepts.md                     # Core concepts: Run, Step, Branch, Promotion, Replay, Diff, Eval
├── sdk/
│   ├── python.md                   # Python SDK full reference
│   ├── typescript.md               # TypeScript SDK full reference
│   └── cli.md                      # CLI full reference
├── configuration.md                # .pearity/config.toml full reference
├── providers.md                    # Model provider setup (OpenAI, Anthropic, HTTP, local)
├── integration/
│   ├── langchain.md                # LangChain integration guide
│   ├── llamaindex.md               # LlamaIndex integration guide
│   ├── openai-sdk.md               # Direct OpenAI SDK integration
│   ├── anthropic-sdk.md            # Direct Anthropic SDK integration
│   └── ci-cd.md                    # CI/CD pipeline integration
├── api/
│   ├── rest.md                     # Web UI REST API reference
│   └── data-model.md              # Run/Step/Diff JSON schemas
└── examples/
    ├── basic-agent.md              # Simple agent with model + tool calls
    ├── multi-model.md              # Switching between model presets
    ├── eval-pipeline.md            # Setting up evals + promotion gates
    └── replay-debug.md             # Using replay to debug a regression
```

### 3.2 Page Count

Target: **15-20 pages total**. Not 100+. Each page is self-contained for its topic. A developer (or LLM) should never need more than 2 pages open simultaneously to complete a task.

---

## 4. llms.txt Files

### 4.1 llms.txt

The concise entry point. An LLM reads this first to understand what Pearity is and where to find specifics.

```markdown
# Pearity

> Version control for AI execution. Captures every LLM/agent run as an immutable, content-addressed artifact that can be replayed, diffed, evaluated, promoted, and branched.

## Docs

- [Quickstart](https://docs.pearity.dev/quickstart.md): Install and capture your first run in 5 minutes.
- [Python SDK](https://docs.pearity.dev/sdk/python.md): Full Python API reference with examples.
- [TypeScript SDK](https://docs.pearity.dev/sdk/typescript.md): Full TypeScript API reference with examples.
- [CLI Reference](https://docs.pearity.dev/sdk/cli.md): All CLI commands with flags and examples.
- [Configuration](https://docs.pearity.dev/configuration.md): .pearity/config.toml full reference with all options and defaults.
- [Providers](https://docs.pearity.dev/providers.md): Model provider setup (OpenAI, Anthropic, HTTP, local).
- [Concepts](https://docs.pearity.dev/concepts.md): Core concepts — Run, Step, Branch, Promotion, Replay, Diff, Eval.
- [Data Model](https://docs.pearity.dev/api/data-model.md): Run and Step JSON schemas.
- [REST API](https://docs.pearity.dev/api/rest.md): Web UI REST API reference.
- [CI/CD Integration](https://docs.pearity.dev/integration/ci-cd.md): Using Pearity in CI pipelines.
- [Examples](https://docs.pearity.dev/examples/basic-agent.md): Complete working examples.

## Quick Install

pip: `pip install pearity`
npm: `npm install pearity`
CLI: `curl -fsSL https://get.pearity.dev | sh`

## Quick Usage (Python)

\`\`\`python
import pearity

pearity.init()

@pearity.trace
def my_agent(query: str) -> str:
    response = pearity.model("default").complete(
        messages=[{"role": "user", "content": query}]
    )
    return response.content

result = my_agent("summarize this document")
# Run captured automatically. View with: pearity log
\`\`\`

## Quick Usage (TypeScript)

\`\`\`typescript
import { pearity } from 'pearity';

pearity.init();

const agent = pearity.trace(async (query: string) => {
  const response = await pearity.model("default").complete({
    messages: [{ role: "user", content: query }],
  });
  return response.content;
});

const result = await agent("summarize this document");
// Run captured automatically. View with: pearity log
\`\`\`
```

### 4.2 llms-full.txt

A single concatenated file containing the full content of all doc pages. This is for LLMs that can ingest the whole thing into their context window (100k+ tokens).

**Generation:** Automated as part of the docs build. Concatenate all `.md` files in order with clear section separators:

```
========================================
FILE: quickstart.md
========================================

[full content of quickstart.md]

========================================
FILE: sdk/python.md
========================================

[full content of sdk/python.md]

...
```

**Target size:** Under 80k tokens. If it exceeds this, the individual pages are too verbose.

---

## 5. Page Templates

### 5.1 SDK Reference Page Template

Every SDK page (Python, TypeScript) must follow this exact structure. Consistency is critical for LLM pattern matching.

```markdown
# Pearity [Language] SDK

> One-sentence summary.

## Installation

[Exact install command. No ambiguity.]

## Setup

[Minimal setup code to initialize Pearity. Complete and runnable.]

## Core API

### pearity.init(config?)

[One-line description.]

**Parameters:**
| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| config    | PearityConfig | No | {} | ... |

**Example:**
\`\`\`[language]
[complete, runnable example]
\`\`\`

### pearity.trace(fn)

[Same format for every function.]

### pearity.model(preset)

[Same format.]

### pearity.tool(name)

[Same format.]

## Configuration

[How to configure via code vs. config.toml. Show both.]

## Complete Examples

### Example 1: Basic Agent
[Full working example, 20-40 lines, with comments explaining each Pearity call.]

### Example 2: Multi-Model Pipeline
[Full working example.]

### Example 3: Auto-Instrumentation (Zero Code Changes)
[Full working example.]

## Troubleshooting

| Problem | Cause | Fix |
|---------|-------|-----|
| [common error] | [why] | [exact fix] |
```

### 5.2 Configuration Reference Page Template

```markdown
# Configuration Reference

> All Pearity configuration options for .pearity/config.toml.

## Minimal Configuration

\`\`\`toml
[project]
name = "my-app"
\`\`\`

[Explain: this is the only required config. Everything else has defaults.]

## Full Configuration (All Options with Defaults)

\`\`\`toml
[project]
name = "my-app"                     # Required. Project name.
version = "0.1.0"                   # Optional. Default: "0.0.0"

[storage]
backend = "local"                   # "local" | "s3" | "gcs". Default: "local"
path = ".pearity"                   # Default: ".pearity"
compression = "gzip"                # "gzip" | "none". Default: "gzip"
dedup = true                        # Default: true

# ...every option, with type, allowed values, and default
\`\`\`

## Option Reference

### [project]

| Key | Type | Required | Default | Description |
|-----|------|----------|---------|-------------|
| name | string | Yes | — | Project name |
| version | string | No | "0.0.0" | Project version |

### [storage]

[Same table format for every section.]

### [presets.<name>]

[Same format. Include a complete example preset.]
```

### 5.3 CLI Reference Page Template

```markdown
# CLI Reference

> All Pearity CLI commands.

## Global Flags

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| --dir | -d | . | Project directory |
| --verbose | -v | false | Verbose output |

## Commands

### pearity init

Initialize a new Pearity project.

**Usage:** `pearity init [--name <name>]`

**Flags:**
| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| --name | No | directory name | Project name |

**Example:**
\`\`\`bash
$ pearity init --name my-agent
Created .pearity/ in /home/user/my-agent
\`\`\`

**Output:** Creates `.pearity/` directory with `config.toml`.

### pearity run

[Same format for every command. Always show example with realistic output.]

### pearity log

[Same format.]
```

### 5.4 Integration Guide Template

```markdown
# Pearity + [Framework] Integration

> How to add Pearity tracing to an existing [Framework] application.

## Before (Without Pearity)

\`\`\`[language]
[Complete working example of a typical Framework app, 15-30 lines]
\`\`\`

## After (With Pearity)

\`\`\`[language]
[Same example with Pearity added. Highlight the changed/added lines with comments.]
# ← ADDED: import pearity
# ← ADDED: initialize
# ← CHANGED: wrap model call with pearity.model()
\`\`\`

## What Changed

[3-5 bullet points. Exact lines that changed and why.]

## Verifying It Works

\`\`\`bash
$ pearity log
abc1234f  main  just now  claude-sonnet  5 steps  $0.003
\`\`\`

## Advanced: [Framework-specific features]

[If the framework has callbacks, hooks, or middleware that Pearity integrates with, show it here.]
```

### 5.5 Example Page Template

```markdown
# Example: [Title]

> One-sentence description of what this example demonstrates.

## Prerequisites

- Pearity installed (`pip install pearity`)
- [Any other requirements]

## Full Code

\`\`\`[language]
[COMPLETE, RUNNABLE code. Not excerpts. A developer should be able to
copy this entire block, save it to a file, and run it.]
\`\`\`

## Running It

\`\`\`bash
$ pearity run -- python example.py
Run captured: abc1234f (5 steps, 1.2s, $0.003)

$ pearity show abc1234f --steps
▼ run abc1234f
  ├── model_call: "generate" [claude-sonnet] (0.8s)
  ├── tool_call: "search" (0.3s)
  └── model_call: "refine" [gpt-4o] (0.1s)
\`\`\`

## What's Happening

[3-5 sentences explaining what Pearity captured and why it's useful.]
```

---

## 6. Writing Rules

These rules apply to every page. They exist specifically to improve LLM comprehension.

### 6.1 Code Examples

- **Always complete.** Every code block must include imports, initialization, and the actual operation. Never show a function call without showing where the import came from.
- **Always annotated.** Use the correct language identifier on every fenced code block (` ```python `, ` ```typescript `, ` ```bash `, ` ```toml `). Never use bare ` ``` `.
- **Always realistic.** Use realistic variable names, realistic prompts, realistic model responses in examples. Not `foo`, `bar`, `baz`.
- **One block per concept.** Don't mix setup and usage in the same code block. Use separate blocks with a sentence between them explaining what's happening.
- **Show output.** For CLI commands and SDK calls that produce visible output, show the expected output immediately after the code block.
- **Pin versions.** When showing install commands, pin to the current major version: `pip install pearity>=0.1,<1.0`.

### 6.2 Prose

- **First sentence of every page** is a complete summary of what the page covers. LLMs often only read the first few lines to decide relevance.
- **No forward references.** Never write "we'll cover this later" or "see the advanced section." If something is needed, explain it now or link explicitly.
- **No assumed context.** Every page must work if read in isolation. If a page references a concept from another page, include a one-sentence inline explanation and a link.
- **Active voice, imperative mood for instructions.** "Run `pearity init`" not "You should run `pearity init`" or "The `pearity init` command can be used to..."
- **Maximum 3 sentences between code blocks.** Docs are for showing, not telling. If you're writing a 4th sentence without a code example, you need a code example.

### 6.3 Tables

- **Use tables for enumerated options.** Parameters, flags, config keys, enum values — always in tables, never in prose.
- **Standard columns.** Every parameter table has: Name, Type, Required, Default, Description. In that order. Every time.
- **Default column is never empty.** If there is no default, write `—` (em dash). If the default is empty string, write `""`. If the default is undefined/null, write `null`.

### 6.4 Semantic Markers

Use these consistently so LLMs can identify important content:

- `> Blockquote` at the top of each page: one-sentence summary.
- `**Required.**` or `**Optional.**` before parameter descriptions when inline.
- `<!-- LLM-IMPORTANT: ... -->` HTML comments for critical information that LLMs should prioritize (e.g., breaking changes, common pitfalls). These are invisible to human readers but parsed by LLMs.
- `⚠️ WARNING:` prefix for common mistakes.
- `✅ CORRECT:` / `❌ WRONG:` for showing right vs. wrong patterns.

### 6.5 Anti-Patterns to Avoid

| Don't | Do Instead |
|-------|------------|
| "See the configuration docs for details" | Inline the relevant config options or link with a one-sentence summary |
| Showing partial imports | Show complete imports every time |
| `...` in code to elide sections | Show the full code, or split into separate focused examples |
| Documenting 3 ways to do the same thing without recommendation | Show the recommended way first, then mention alternatives in a "Other approaches" subsection |
| Describing behavior in prose without showing code | Show code first, describe after |
| Version-specific caveats without version numbers | Always specify which versions are affected |
| Unexplained magic strings (`"default"`, `"main"`) | Explain what they refer to on first use |

---

## 7. Concepts Page Spec

The concepts page is critical because LLMs need a mental model of Pearity before they can generate correct integration code.

### 7.1 Required Concepts (in this order)

Each concept gets a 2-3 sentence definition, a concrete analogy, and a minimal code/CLI example.

1. **Run** — The atomic unit. Analogy: a git commit, but for an execution trace instead of source code. Show `pearity show <id>` output.

2. **Step** — A node in the execution tree within a Run. Three types: model_call, tool_call, computation. Show the step tree from `pearity show <id> --steps`.

3. **Content Hash** — Every Run and Step is identified by the SHA-256 hash of its content. Two identical executions produce the same hash. Analogy: git's content-addressed objects.

4. **Branch** — A named pointer to a Run, just like a git branch points to a commit. `main` is the default branch.

5. **Tag** — An immutable label on a Run. Like git tags.

6. **Model Preset** — A named configuration that maps to a provider + model + parameters. User code references presets, never vendors. Show a config.toml preset and its usage.

7. **Diff** — Structural comparison of two Runs: input changes, config changes, step-by-step output changes. Show `pearity diff` output.

8. **Replay** — Re-execute a Run. Three modes: frozen (stored outputs), live (real API calls), hybrid (selective). Show `pearity replay` command.

9. **Eval** — A test that checks properties of a Run or compares two Runs. Three types: assertion, comparison, scoring.

10. **Promotion** — Moving a Run to a named stage (staging, production). A gate for deploying AI system changes.

### 7.2 Relationship Diagram

Include an ASCII diagram showing how concepts relate:

```
Branch ("main") ──points to──→ Run (abc1234)
                                  │
                                  ├── Step: model_call ("generate")
                                  ├── Step: tool_call ("search")
                                  └── Step: model_call ("refine")

Tag ("v1.0") ──points to──→ Run (abc1234)
Promotion ("production") ──points to──→ Run (def5678)

Diff: Run(abc1234) ←──compared──→ Run(def5678)
Replay: Run(abc1234) ──re-executed──→ Run(ghi9012)  [parent: abc1234]
Eval: Run(abc1234) ──evaluated──→ EvalReport { passed: true, score: 0.92 }
```

---

## 8. SEO and Discoverability for LLMs

### 8.1 How LLMs Find Docs

LLMs encounter Pearity docs through:

1. **Direct paste** — Developer pastes a URL or doc content into the conversation.
2. **Web search** — LLM searches "pearity python sdk" and reads the top result.
3. **llms.txt** — LLM fetches `docs.pearity.dev/llms.txt` as a first step.
4. **README** — LLM reads the GitHub README which links to docs.
5. **Package registry** — LLM reads the PyPI/npm package description.

### 8.2 Optimizations

- **README.md** must contain a complete minimal example (install + init + capture a run). Not a teaser that links elsewhere.
- **PyPI long_description** and **npm README** must contain the same minimal example.
- **Every page's `<title>` and first `<h1>`** must include "Pearity" and the specific topic (e.g., "Pearity Python SDK Reference"). LLMs use titles to assess relevance.
- **Canonical URLs** must be clean: `docs.pearity.dev/sdk/python` not `docs.pearity.dev/docs/v1/reference/sdks/python/latest/`.
- **No JavaScript-rendered content.** All doc pages must be static HTML or markdown. LLM web fetchers often don't execute JS.
- **No auth walls.** All docs are fully public. No cookie banners, signup gates, or "sign in to see examples."

### 8.3 Structured Data

Include JSON-LD on each page for the `SoftwareSourceCode` and `TechArticle` schema types. This helps search-grounded LLMs identify the content type.

---

## 9. Build and Hosting

### 9.1 Static Site Generator

**Recommended:** Use a simple markdown-to-HTML generator. Candidates:

| Tool | Rationale |
|------|-----------|
| **mdBook** (Rust) | Aligns with Rust toolchain. Simple, fast, good search. |
| **Docusaurus** | React-based, good for versioned docs. Heavier. |
| **MkDocs + Material** | Python-based, clean output, widely used. |
| **Astro** | Static output, modern, flexible. |

**Recommendation for Pearity:** mdBook. It's fast, produces clean static HTML, is a single binary (Rust), and the output is LLM-friendly because it's simple HTML without heavy JS frameworks.

### 9.2 Build Pipeline

```bash
# Generate llms-full.txt from all markdown files
python scripts/build-llms-full.py docs/ > docs/llms-full.txt

# Build static site
mdbook build docs/

# Output: docs/book/ (static HTML, ready to deploy)
```

### 9.3 llms-full.txt Build Script

```python
# scripts/build-llms-full.py
import os
import sys

PAGE_ORDER = [
    "quickstart.md",
    "concepts.md",
    "sdk/python.md",
    "sdk/typescript.md",
    "sdk/cli.md",
    "configuration.md",
    "providers.md",
    "integration/langchain.md",
    "integration/llamaindex.md",
    "integration/openai-sdk.md",
    "integration/anthropic-sdk.md",
    "integration/ci-cd.md",
    "api/rest.md",
    "api/data-model.md",
    "examples/basic-agent.md",
    "examples/multi-model.md",
    "examples/eval-pipeline.md",
    "examples/replay-debug.md",
]

docs_dir = sys.argv[1]

for page in PAGE_ORDER:
    path = os.path.join(docs_dir, page)
    if os.path.exists(path):
        print(f"\n{'=' * 60}")
        print(f"FILE: {page}")
        print(f"{'=' * 60}\n")
        with open(path) as f:
            print(f.read())
```

### 9.4 CI Checks

Run on every docs PR:

- [ ] **All code blocks have language annotations.** Fail if any bare ` ``` ` found.
- [ ] **All code examples pass syntax check.** Extract Python blocks → `py_compile`. Extract TypeScript blocks → `tsc --noEmit`.
- [ ] **All parameter tables have Required and Default columns.** Regex check.
- [ ] **llms-full.txt is under 80k tokens.** Count with `tiktoken`.
- [ ] **No broken internal links.** Markdown link checker.
- [ ] **Every page starts with a blockquote summary.** Regex check.

---

## 10. Milestones

### M-DOCS-1: Core Docs (Alongside M8: Python SDK)

- [ ] `llms.txt` with quick install + usage examples
- [ ] `quickstart.md` — install to first run in <5 minutes
- [ ] `concepts.md` — all 10 concepts with definitions, analogies, examples
- [ ] `sdk/python.md` — full Python SDK reference following template
- [ ] `configuration.md` — full config.toml reference with all defaults
- [ ] `providers.md` — setup guides for OpenAI, Anthropic, HTTP, local
- [ ] Build pipeline producing static site + `llms-full.txt`
- [ ] **Test:** Give an LLM only `llms.txt` and ask it to instrument a sample agent. Code must work without edits.

### M-DOCS-2: Full Coverage (Alongside M9-M12)

- [ ] `sdk/typescript.md` — full TypeScript SDK reference
- [ ] `sdk/cli.md` — all CLI commands with flags, examples, expected output
- [ ] `api/rest.md` — Web UI REST API reference
- [ ] `api/data-model.md` — Run/Step JSON schemas with example payloads
- [ ] All 4 integration guides (LangChain, LlamaIndex, OpenAI SDK, Anthropic SDK)
- [ ] `integration/ci-cd.md` — GitHub Actions, GitLab CI examples
- [ ] All 4 example pages with complete runnable code
- [ ] CI checks passing on all pages
- [ ] **Test:** Give an LLM `llms-full.txt` and ask it to set up Pearity with evals in a CI pipeline. Generated config + code must be valid.

### M-DOCS-3: Validation and Iteration

- [ ] Run 10 real LLM integration tests: give 3 different LLMs (Claude, GPT-4, Gemini) the docs and ask each to perform 3-4 different integration tasks. Log failures.
- [ ] Fix every failure by improving the relevant doc page.
- [ ] Establish a "docs regression test" that re-runs these prompts on every docs change.
- [ ] Token count audit: ensure `llms-full.txt` stays under 80k tokens.
