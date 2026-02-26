"""Tests for the Pearity Python SDK core."""
from __future__ import annotations

import json
from pathlib import Path

import pytest

from pearity.core import RunContext, run_context


@pytest.fixture()
def pearity_dir(tmp_path: Path) -> Path:
    d = tmp_path / ".pearity"
    for sub in ["objects", "runs", "refs/heads", "refs/tags", "refs/promotions", "index"]:
        (d / sub).mkdir(parents=True)
    return d


def test_run_basic(pearity_dir: Path) -> None:
    ctx = RunContext(
        inputs={"query": "hello"},
        config={"name": "test-run"},
        pearity_dir=pearity_dir,
    )
    ctx.record_computation("step1", input={"x": 1}, output={"y": 2})
    run_data = ctx.finalize()

    assert run_data["status"] == "complete"
    assert len(run_data["steps"]) == 1
    assert run_data["inputs"] == {"query": "hello"}

    run_files = [f for f in (pearity_dir / "runs").iterdir() if f.suffix == ".json" and ".step." not in f.name]
    assert len(run_files) == 1
    saved = json.loads(run_files[0].read_text())
    assert saved["id"] == run_data["id"]


def test_run_context_manager(pearity_dir: Path) -> None:
    with RunContext(inputs={"x": 42}, pearity_dir=pearity_dir) as ctx:
        step_id = ctx.record_computation("compute", input=42, output=84)
        assert isinstance(step_id, str) and len(step_id) == 64


def test_run_id_determinism(pearity_dir: Path) -> None:
    """Same inputs + config + steps → same run ID."""

    def make() -> str:
        ctx = RunContext(inputs={"q": "test"}, config={"name": "det"}, pearity_dir=pearity_dir)
        ctx.record_computation("step", input={"a": 1}, output={"b": 2})
        return ctx.finalize()["id"]

    assert make() == make()


def test_model_call_token_accounting(pearity_dir: Path) -> None:
    ctx = RunContext(pearity_dir=pearity_dir)
    ctx.record_model_call(
        preset="fast",
        request={"messages": [{"role": "user", "content": "hi"}]},
        response={"content": "hello!"},
        provider="openai",
        model_id="gpt-4o-mini",
        prompt_tokens=10,
        completion_tokens=5,
    )
    run_data = ctx.finalize()
    assert run_data["timing"]["prompt_tokens"] == 10
    assert run_data["timing"]["completion_tokens"] == 5
    assert run_data["timing"]["total_tokens"] == 15


def test_tool_call_recording(pearity_dir: Path) -> None:
    ctx = RunContext(pearity_dir=pearity_dir)
    ctx.record_tool_call("search", request={"q": "python"}, response=["r1", "r2"], duration_ms=50)
    run_data = ctx.finalize()
    assert len(run_data["steps"]) == 1


def test_index_appended(pearity_dir: Path) -> None:
    ctx = RunContext(pearity_dir=pearity_dir)
    ctx.record_computation("x", input=1, output=2)
    run_data = ctx.finalize()

    idx_lines = (pearity_dir / "index" / "runs.idx").read_text().strip().splitlines()
    assert len(idx_lines) == 1
    entry = json.loads(idx_lines[0])
    assert entry["id"] == run_data["id"]


def test_branch_ref_written(pearity_dir: Path) -> None:
    ctx = RunContext(branch="experiment", pearity_dir=pearity_dir)
    ctx.record_computation("s", input=None, output=None)
    run_data = ctx.finalize()

    ref_content = (pearity_dir / "refs" / "heads" / "experiment").read_text()
    assert ref_content == run_data["id"]
