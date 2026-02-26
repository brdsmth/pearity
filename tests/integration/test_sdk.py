"""
Integration tests for the Pearity Python SDK.

Tests the full end-to-end flow: SDK captures a run → files are written to
.pearity/ → the JSON on disk matches the expected structure.

Run with:
    cd /path/to/pearity
    python -m pytest tests/integration/test_sdk.py -v
"""
import gzip
import json
import subprocess
import sys
from pathlib import Path

import pytest

import pearity
from pearity.core import RunContext


# ── Helpers ───────────────────────────────────────────────────────────────────

def init_pearity(tmp_path: Path) -> Path:
    """Create a minimal .pearity/ directory at tmp_path."""
    pearity_dir = tmp_path / ".pearity"
    pearity_dir.mkdir()
    (pearity_dir / "config.toml").write_text('[project]\nname = "test-project"\n')
    return pearity_dir


def run_manifests(pearity_dir: Path) -> list[Path]:
    """Return only run manifest files (*.json, not *.step.json)."""
    return [f for f in (pearity_dir / "runs").glob("*.json") if ".step." not in f.name]


def read_run(pearity_dir: Path, run_id: str) -> dict:
    run_file = pearity_dir / "runs" / f"{run_id}.json"
    assert run_file.exists(), f"run file not found: {run_file}"
    return json.loads(run_file.read_text())


def read_index(pearity_dir: Path) -> list[dict]:
    idx_file = pearity_dir / "index" / "runs.idx"
    if not idx_file.exists():
        return []
    return [json.loads(line) for line in idx_file.read_text().splitlines() if line.strip()]


# ── Tests ─────────────────────────────────────────────────────────────────────

class TestModelCallCapture:
    def test_run_file_created(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(
            inputs={"query": "summarize this document"},
            config={"name": "test-agent"},
            branch="main",
            pearity_dir=pearity_dir,
        ) as run:
            run.record_model_call(
                preset="fast",
                request={"messages": [{"role": "user", "content": "summarize this document"}]},
                response={"choices": [{"message": {"content": "Here is the summary."}}]},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=120,
                completion_tokens=80,
                cost_usd=0.00003,
            )

        run_files = run_manifests(pearity_dir)
        assert len(run_files) == 1, f"expected 1 run file, found {len(run_files)}"

    def test_run_manifest_fields(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(
            inputs={"query": "test query"},
            config={"name": "my-agent"},
            branch="main",
            pearity_dir=pearity_dir,
        ) as run:
            run.record_model_call(
                preset="strong",
                request={"messages": [{"role": "user", "content": "test"}]},
                response={"content": "response"},
                provider="anthropic",
                model_id="claude-3-5-sonnet",
                prompt_tokens=50,
                completion_tokens=30,
                cost_usd=0.0001,
            )

        run_files = run_manifests(pearity_dir)
        data = json.loads(run_files[0].read_text())

        assert "id" in data
        assert data["branch"] == "main"
        assert data["inputs"]["query"] == "test query"
        assert data["config"]["name"] == "my-agent"
        assert data["status"] == "complete"
        assert "created_at" in data
        assert "timing" in data
        assert len(data["steps"]) == 1

    def test_timing_aggregation(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(
            inputs={"query": "multi-call"},
            branch="main",
            pearity_dir=pearity_dir,
        ) as run:
            run.record_model_call(
                preset="fast",
                request={"messages": []},
                response={"content": "a"},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=100,
                completion_tokens=50,
                cost_usd=0.0001,
            )
            run.record_model_call(
                preset="fast",
                request={"messages": []},
                response={"content": "b"},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=200,
                completion_tokens=100,
                cost_usd=0.0002,
            )

        run_files = run_manifests(pearity_dir)
        data = json.loads(run_files[0].read_text())

        assert data["timing"]["prompt_tokens"] == 300
        assert data["timing"]["completion_tokens"] == 150
        assert data["timing"]["total_tokens"] == 450
        assert abs(data["timing"]["cost_estimate_usd"] - 0.0003) < 1e-9


class TestToolCallCapture:
    def test_tool_call_step_written(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(branch="main", pearity_dir=pearity_dir) as run:
            run.record_tool_call(
                name="web_search",
                request={"query": "latest AI news"},
                response={"results": [{"title": "News", "url": "https://example.com"}]},
                duration_ms=340,
            )

        run_files = run_manifests(pearity_dir)
        run_data = json.loads(run_files[0].read_text())
        assert len(run_data["steps"]) == 1

        step_id = run_data["steps"][0]
        step_file = pearity_dir / "runs" / f"{step_id}.step.json"
        assert step_file.exists(), "step file should be created"

        step_data = json.loads(step_file.read_text())
        assert step_data["step_type"] == "tool_call"
        assert step_data["tool_call"]["tool_name"] == "web_search"
        assert step_data["tool_call"]["duration_ms"] == 340


class TestComputationCapture:
    def test_computation_step_type(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(branch="main", pearity_dir=pearity_dir) as run:
            run.record_computation(
                description="parse query",
                input={"raw": "summarize this"},
                output={"parsed": ["summarize", "this"]},
            )

        run_files = run_manifests(pearity_dir)
        run_data = json.loads(run_files[0].read_text())
        step_id = run_data["steps"][0]
        step_data = json.loads((pearity_dir / "runs" / f"{step_id}.step.json").read_text())

        assert step_data["step_type"] == "computation"
        assert "input_hash" in step_data["computation"]
        assert "output_hash" in step_data["computation"]


class TestMultiStepRun:
    def test_all_three_step_types(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(
            inputs={"query": "research and summarize AI"},
            branch="main",
            pearity_dir=pearity_dir,
        ) as run:
            run.record_computation("parse_query", input="research AI", output=["research", "AI"])
            run.record_tool_call(
                "vector_search",
                request={"query": "AI advances"},
                response={"results": [{"doc": "AI paper", "score": 0.92}]},
                duration_ms=45,
            )
            run.record_model_call(
                preset="strong",
                request={"messages": [{"role": "user", "content": "summarize"}]},
                response={"content": "AI has advanced significantly."},
                provider="anthropic",
                model_id="claude-3-5-sonnet",
                prompt_tokens=500,
                completion_tokens=200,
                cost_usd=0.005,
            )

        run_files = run_manifests(pearity_dir)
        run_data = json.loads(run_files[0].read_text())
        assert len(run_data["steps"]) == 3

        step_files = list((pearity_dir / "runs").glob("*.step.json"))
        assert len(step_files) == 3


class TestFileLayout:
    def test_directory_structure(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(branch="main", pearity_dir=pearity_dir) as run:
            run.record_computation("step", input=1, output=2)

        assert (pearity_dir / "runs").is_dir()
        assert (pearity_dir / "index").is_dir()
        assert (pearity_dir / "refs" / "heads").is_dir()

    def test_branch_ref_written(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(branch="experiment", pearity_dir=pearity_dir) as run:
            run.record_computation("step", input=1, output=2)

        ref_file = pearity_dir / "refs" / "heads" / "experiment"
        assert ref_file.exists(), "branch ref file should be created"
        run_id = ref_file.read_text().strip()
        assert len(run_id) == 64, "branch ref should contain a 64-char SHA-256 hex string"

    def test_index_entry_written(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        with RunContext(branch="main", pearity_dir=pearity_dir) as run:
            run.record_model_call(
                preset="fast",
                request={"messages": []},
                response={"content": "x"},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=10,
                completion_tokens=5,
            )

        entries = read_index(pearity_dir)
        assert len(entries) == 1
        entry = entries[0]
        assert "id" in entry
        assert entry["branch"] == "main"
        assert entry["step_count"] == 1
        assert entry["total_tokens"] == 15
        assert entry["status"] == "complete"

    def test_multiple_runs_append_to_index(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        for i in range(3):
            with RunContext(branch="main", pearity_dir=pearity_dir) as run:
                run.record_computation(f"step_{i}", input=i, output=i + 1)

        entries = read_index(pearity_dir)
        assert len(entries) == 3


class TestLargeBlobs:
    def test_large_response_stored_in_objects(self, tmp_path):
        """Payloads larger than 4 KB should be stored in objects/ as gzip blobs."""
        pearity_dir = init_pearity(tmp_path)

        large_content = "x" * 5000  # 5 KB string
        large_response = {"content": large_content}

        with RunContext(branch="main", pearity_dir=pearity_dir) as run:
            run.record_model_call(
                preset="strong",
                request={"messages": [{"role": "user", "content": "summarize"}]},
                response=large_response,
                provider="anthropic",
                model_id="claude-3-5-sonnet",
                prompt_tokens=100,
                completion_tokens=2000,
                cost_usd=0.05,
            )

        objects_dir = pearity_dir / "objects"
        assert objects_dir.exists(), "objects/ directory should be created for large blobs"

        # Find and decompress a blob, verify it's valid JSON
        gz_files = list(objects_dir.rglob("*.gz"))
        assert len(gz_files) > 0, "at least one large blob should be stored"

        for gz_file in gz_files:
            data = gzip.decompress(gz_file.read_bytes())
            blob = json.loads(data)  # must be valid JSON
            _ = blob  # silence linter


class TestContentHashing:
    def test_same_inputs_same_run_id(self, tmp_path):
        """Two runs with identical logical content should produce the same run ID."""
        pearity_dir = init_pearity(tmp_path)

        def capture():
            ctx = RunContext(
                inputs={"query": "deterministic"},
                config={"name": "agent"},
                branch="main",
                pearity_dir=pearity_dir,
            )
            ctx._started = 0.0  # normalize wall clock
            ctx.record_computation("step", input={"x": 1}, output={"y": 2})
            return ctx.finalize()

        run_a = capture()
        run_b = capture()

        assert run_a["id"] == run_b["id"], (
            "runs with identical inputs, config, and steps should have the same ID"
        )

    def test_different_inputs_different_run_id(self, tmp_path):
        pearity_dir = init_pearity(tmp_path)

        ctx_a = RunContext(inputs={"query": "alpha"}, branch="main", pearity_dir=pearity_dir)
        ctx_a.record_computation("step", input=1, output=2)
        run_a = ctx_a.finalize()

        ctx_b = RunContext(inputs={"query": "beta"}, branch="main", pearity_dir=pearity_dir)
        ctx_b.record_computation("step", input=1, output=2)
        run_b = ctx_b.finalize()

        assert run_a["id"] != run_b["id"]

    def test_step_content_hash_stable(self, tmp_path):
        """Steps with the same logical content should produce the same content_hash."""
        pearity_dir = init_pearity(tmp_path)

        def make_step_hash():
            ctx = RunContext(branch="main", pearity_dir=pearity_dir)
            step_id = ctx.record_computation("step", input={"key": "value"}, output={"result": 42})
            return step_id

        hash_a = make_step_hash()
        hash_b = make_step_hash()
        assert hash_a == hash_b, "same step content should produce the same hash"
