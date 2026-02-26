#!/usr/bin/env python3
"""
Fixture generator for Pearity.

Populates a .pearity/ directory with representative seeded runs across
multiple branches, models, and step types. Useful for:
  - UI development without running real agents
  - API endpoint testing
  - Manual smoke testing

Usage:
    # Generate in a new temp directory (prints path)
    python tests/fixtures/generate.py

    # Generate into a specific path (will create .pearity/ inside it)
    python tests/fixtures/generate.py /path/to/project

    # Generate into the current working directory
    python tests/fixtures/generate.py .
"""
import sys
import time
from pathlib import Path

# Allow running from anywhere in the repo
_REPO_ROOT = Path(__file__).parent.parent.parent
sys.path.insert(0, str(_REPO_ROOT / "sdks" / "python"))

import pearity  # noqa: E402
from pearity.core import RunContext  # noqa: E402


def capture(
    inputs: dict,
    config: dict,
    branch: str,
    project_dir: Path,
    steps_fn,
    tags: list[str] | None = None,
) -> dict:
    """Run steps_fn inside a RunContext and return the run dict."""
    ctx = RunContext(
        inputs=inputs,
        config=config,
        branch=branch,
        pearity_dir=project_dir / ".pearity",
    )
    steps_fn(ctx)
    if tags:
        ctx.tags.extend(tags)
    return ctx.finalize()


def generate(project_dir: Path) -> None:
    pearity_dir = project_dir / ".pearity"
    pearity_dir.mkdir(parents=True, exist_ok=True)
    (pearity_dir / "config.toml").write_text(
        '[project]\nname = "pearity-fixture"\n\n'
        '[presets.fast]\nprovider = "openai"\nmodel = "gpt-4o-mini"\n\n'
        '[presets.strong]\nprovider = "anthropic"\nmodel = "claude-3-5-sonnet"\n'
    )

    print(f"Generating fixtures in: {pearity_dir}")

    runs = []

    # ── Branch: main — basic pipeline runs ───────────────────────────────────

    def basic_rag(ctx: RunContext) -> None:
        ctx.record_computation(
            "parse_query",
            input={"raw": ctx.inputs.get("query", "")},
            output={"tokens": ctx.inputs.get("query", "").split()},
        )
        ctx.record_tool_call(
            "vector_search",
            request={"query": ctx.inputs.get("query", ""), "top_k": 5},
            response={"results": [
                {"doc_id": "doc-001", "score": 0.94, "text": "Relevant passage one."},
                {"doc_id": "doc-002", "score": 0.87, "text": "Relevant passage two."},
            ]},
            duration_ms=42,
        )
        ctx.record_model_call(
            preset="strong",
            request={"messages": [
                {"role": "system", "content": "You are a helpful assistant."},
                {"role": "user", "content": f"Answer: {ctx.inputs.get('query', '')}"},
            ]},
            response={"content": "Based on the retrieved documents, here is a comprehensive answer."},
            provider="anthropic",
            model_id="claude-3-5-sonnet",
            prompt_tokens=450,
            completion_tokens=180,
            cost_usd=0.0024,
        )

    queries = [
        "What are the latest advances in fusion energy?",
        "How does retrieval-augmented generation work?",
        "What caused the 2008 financial crisis?",
        "Explain transformer architecture",
        "What is the CAP theorem?",
    ]

    for q in queries:
        run = capture(
            inputs={"query": q},
            config={"name": "rag-pipeline", "version": "1.0"},
            branch="main",
            project_dir=project_dir,
            steps_fn=basic_rag,
        )
        runs.append(run)
        time.sleep(0.01)  # ensure distinct created_at timestamps

    # ── Branch: main — simple single-step runs ────────────────────────────────

    def simple_classify(ctx: RunContext) -> None:
        ctx.record_model_call(
            preset="fast",
            request={"messages": [{"role": "user", "content": f"Classify: {ctx.inputs.get('text', '')}"}]},
            response={"content": "positive", "confidence": 0.92},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=80,
            completion_tokens=20,
            cost_usd=0.00003,
        )

    for text in ["I love this product!", "This is terrible.", "It's okay, nothing special."]:
        run = capture(
            inputs={"text": text},
            config={"name": "sentiment-classifier"},
            branch="main",
            project_dir=project_dir,
            steps_fn=simple_classify,
            tags=["sentiment"],
        )
        runs.append(run)
        time.sleep(0.01)

    # ── Branch: experiment/prompt-v2 — modified prompt runs ──────────────────

    def rag_v2(ctx: RunContext) -> None:
        ctx.record_computation(
            "parse_query",
            input={"raw": ctx.inputs.get("query", "")},
            output={"tokens": ctx.inputs.get("query", "").split(), "version": 2},
        )
        ctx.record_tool_call(
            "vector_search",
            request={"query": ctx.inputs.get("query", ""), "top_k": 10, "rerank": True},
            response={"results": [
                {"doc_id": "doc-001", "score": 0.97, "text": "Better passage one."},
                {"doc_id": "doc-003", "score": 0.91, "text": "Better passage three."},
            ]},
            duration_ms=38,
        )
        ctx.record_model_call(
            preset="strong",
            request={"messages": [
                {"role": "system", "content": "You are an expert assistant. Be concise and cite sources."},
                {"role": "user", "content": f"Answer with citations: {ctx.inputs.get('query', '')}"},
            ]},
            response={"content": "Based on sources [1] and [2], here is a concise answer with citations."},
            provider="anthropic",
            model_id="claude-3-5-sonnet",
            prompt_tokens=520,
            completion_tokens=140,
            cost_usd=0.0019,
        )

    for q in queries[:3]:
        run = capture(
            inputs={"query": q},
            config={"name": "rag-pipeline", "version": "2.0"},
            branch="experiment/prompt-v2",
            project_dir=project_dir,
            steps_fn=rag_v2,
        )
        runs.append(run)
        time.sleep(0.01)

    # ── Branch: main — tagged release runs ───────────────────────────────────

    def multi_model_pipeline(ctx: RunContext) -> None:
        ctx.record_model_call(
            preset="fast",
            request={"messages": [{"role": "user", "content": "Expand: " + ctx.inputs.get("query", "")}]},
            response={"content": "Expanded query with synonyms and related terms."},
            provider="openai",
            model_id="gpt-4o-mini",
            prompt_tokens=60,
            completion_tokens=40,
            cost_usd=0.00002,
        )
        ctx.record_tool_call(
            "web_search",
            request={"query": "expanded query terms"},
            response={"results": [{"title": "Article 1", "snippet": "...relevant content..."}]},
            duration_ms=280,
        )
        ctx.record_model_call(
            preset="strong",
            request={"messages": [{"role": "user", "content": "Synthesize and summarize."}]},
            response={"content": "Here is the synthesized answer from web sources."},
            provider="anthropic",
            model_id="claude-3-5-sonnet",
            prompt_tokens=800,
            completion_tokens=350,
            cost_usd=0.0082,
        )

    for q in queries[:2]:
        run = capture(
            inputs={"query": q},
            config={"name": "multi-model-search"},
            branch="main",
            project_dir=project_dir,
            steps_fn=multi_model_pipeline,
            tags=["v1.0", "release"],
        )
        runs.append(run)
        time.sleep(0.01)

    # ── Promotions ────────────────────────────────────────────────────────────
    # Promote two runs to staging and production

    promotions_dir = pearity_dir / "refs" / "promotions"
    promotions_dir.mkdir(parents=True, exist_ok=True)

    # staging → most recent experiment/prompt-v2 run
    exp_runs = [r for r in runs if r.get("branch") == "experiment/prompt-v2"]
    if exp_runs:
        (promotions_dir / "staging").write_text(exp_runs[-1]["id"])

    # production → most recent v1.0-tagged main run
    tagged_runs = [r for r in runs if "v1.0" in r.get("tags", [])]
    if tagged_runs:
        (promotions_dir / "production").write_text(tagged_runs[-1]["id"])

    # ── Summary ───────────────────────────────────────────────────────────────

    total = len(runs)
    branches = sorted({r.get("branch", "main") for r in runs})
    tagged = [r for r in runs if r.get("tags")]
    total_tokens = sum(r.get("timing", {}).get("total_tokens", 0) for r in runs)
    total_cost = sum(r.get("timing", {}).get("cost_estimate_usd", 0) or 0 for r in runs)

    print(f"\n✓ Generated {total} runs")
    print(f"  Branches: {', '.join(branches)}")
    print(f"  Tagged runs: {len(tagged)}")
    print(f"  Total tokens: {total_tokens:,}")
    print(f"  Total cost: ${total_cost:.4f}")
    print(f"\n  staging  → {exp_runs[-1]['id'][:12]}..." if exp_runs else "")
    print(f"  production → {tagged_runs[-1]['id'][:12]}..." if tagged_runs else "")
    print(f"\n  View with: pearity log --path {project_dir}")
    print(f"  Web UI:    pearity ui --path {project_dir}")


if __name__ == "__main__":
    import tempfile

    if len(sys.argv) > 1:
        target = Path(sys.argv[1]).resolve()
    else:
        target = Path(tempfile.mkdtemp(prefix="pearity-fixtures-"))

    generate(target)
