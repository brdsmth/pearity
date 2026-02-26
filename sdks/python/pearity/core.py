"""Core run capture logic for the Pearity Python SDK."""
from __future__ import annotations

import contextlib
import contextvars
import gzip
import hashlib
import json
import subprocess
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Generator


def _detect_git_branch() -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "--abbrev-ref", "HEAD"],
            stderr=subprocess.DEVNULL,
        ).decode().strip() or "main"
    except Exception:
        return "main"

# Context variable for the active run (async-safe)
_active_run: contextvars.ContextVar[RunContext | None] = contextvars.ContextVar(
    "_active_run", default=None
)

LARGE_BLOB_THRESHOLD = 4096  # bytes


def get_active_run() -> RunContext | None:
    """Return the currently active RunContext, if any."""
    return _active_run.get()


def _sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _hash_value(value: Any) -> str:
    serialized = json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
    return _sha256(serialized)


class StepRecord:
    def __init__(self, name: str, step_type: str) -> None:
        self.id: str = ""
        self.name = name
        self.step_type = step_type
        self.started_at = datetime.now(timezone.utc).isoformat()
        self.ended_at: str = ""
        self.model_call: dict | None = None
        self.tool_call: dict | None = None
        self.computation: dict | None = None
        self.children: list[str] = []
        self.content_hash: str = ""

    def finalize(self) -> None:
        self.ended_at = datetime.now(timezone.utc).isoformat()
        # Exclude timestamps from content hash — hash only logical content, not timing.
        content = {
            "name": self.name,
            "step_type": self.step_type,
            "model_call": self.model_call,
            "tool_call": self.tool_call,
            "computation": self.computation,
        }
        content_bytes = json.dumps(content, sort_keys=True, separators=(",", ":")).encode()
        self.content_hash = _sha256(content_bytes)
        self.id = self.content_hash

    def to_dict(self) -> dict:
        return {
            "id": self.id,
            "name": self.name,
            "step_type": self.step_type,
            "started_at": self.started_at,
            "ended_at": self.ended_at,
            "model_call": self.model_call,
            "tool_call": self.tool_call,
            "computation": self.computation,
            "children": self.children,
            "content_hash": self.content_hash,
        }


class RunContext:
    """
    Captures a single AI execution run.

    Usage (context manager)::

        with pearity.run_context(inputs={"query": "hello"}) as run:
            run.record_model_call(
                preset="fast",
                request={...},
                response={...},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=10,
                completion_tokens=5,
            )

    Usage (manual)::

        run = pearity.RunContext(inputs={"query": "hello"})
        run.record_computation("post-process", input=raw, output=processed)
        run.finalize()
    """

    def __init__(
        self,
        inputs: dict[str, Any] | None = None,
        config: dict[str, Any] | None = None,
        branch: str | None = None,
        pearity_dir: str | Path | None = None,
    ) -> None:
        self.inputs = inputs or {}
        self.config = config or {"name": "sdk-run"}
        self.branch = branch if branch is not None else _detect_git_branch()
        self.tags: list[str] = []
        self.created_at = datetime.now(timezone.utc).isoformat()
        self._steps: list[StepRecord] = []
        self._step_stack: list[StepRecord] = []
        self._started = time.monotonic()
        self._prompt_tokens: int = 0
        self._completion_tokens: int = 0
        self._cost_usd: float = 0.0
        self._token_var: contextvars.Token | None = None

        if pearity_dir is not None:
            self._pearity_dir = Path(pearity_dir)
        else:
            cwd = Path.cwd()
            candidate = cwd / ".pearity"
            self._pearity_dir = candidate if candidate.exists() else cwd / ".pearity"

    # ── Context manager ────────────────────────────────────────────────
    def __enter__(self) -> RunContext:
        self._token_var = _active_run.set(self)
        return self

    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        if self._token_var is not None:
            _active_run.reset(self._token_var)
        if exc_type is None:
            try:
                self.finalize()
            except Exception as e:
                print(f"[pearity] Warning: failed to finalize run: {e}")

    # ── Step recording ─────────────────────────────────────────────────
    def record_model_call(
        self,
        preset: str,
        request: Any,
        response: Any,
        provider: str = "",
        model_id: str = "",
        fingerprint: str = "",
        prompt_tokens: int = 0,
        completion_tokens: int = 0,
        cost_usd: float = 0.0,
    ) -> str:
        """Record a model call step."""
        req_bytes = json.dumps(request, sort_keys=True, separators=(",", ":")).encode()
        resp_bytes = json.dumps(response, sort_keys=True, separators=(",", ":")).encode()
        req_hash = _sha256(req_bytes)
        resp_hash = _sha256(resp_bytes)

        if len(req_bytes) > LARGE_BLOB_THRESHOLD:
            self._store_blob(req_hash, req_bytes)
        if len(resp_bytes) > LARGE_BLOB_THRESHOLD:
            self._store_blob(resp_hash, resp_bytes)

        self._prompt_tokens += prompt_tokens
        self._completion_tokens += completion_tokens
        self._cost_usd += cost_usd

        total = prompt_tokens + completion_tokens
        step = StepRecord(name=f"model_call:{preset}", step_type="model_call")
        step.model_call = {
            "preset": preset,
            "request_hash": req_hash,
            "response_hash": resp_hash,
            "provider": provider,
            "model_id": model_id,
            "fingerprint": fingerprint or f"{provider}:{model_id}",
            "usage": {
                "prompt_tokens": prompt_tokens,
                "completion_tokens": completion_tokens,
                "total_tokens": total,
            },
        }
        step.finalize()
        self._append_step(step)
        return step.id

    def record_tool_call(
        self,
        name: str,
        request: Any,
        response: Any,
        duration_ms: float = 0.0,
    ) -> str:
        """Record a tool call step."""
        req_bytes = json.dumps(request, sort_keys=True, separators=(",", ":")).encode()
        resp_bytes = json.dumps(response, sort_keys=True, separators=(",", ":")).encode()
        req_hash = _sha256(req_bytes)
        resp_hash = _sha256(resp_bytes)

        if len(req_bytes) > LARGE_BLOB_THRESHOLD:
            self._store_blob(req_hash, req_bytes)
        if len(resp_bytes) > LARGE_BLOB_THRESHOLD:
            self._store_blob(resp_hash, resp_bytes)

        step = StepRecord(name=f"tool_call:{name}", step_type="tool_call")
        step.tool_call = {
            "tool_name": name,
            "tool_schema_hash": "",
            "request_hash": req_hash,
            "response_hash": resp_hash,
            "duration_ms": int(duration_ms),
        }
        step.finalize()
        self._append_step(step)
        return step.id

    def record_computation(
        self,
        description: str,
        input: Any = None,
        output: Any = None,
    ) -> str:
        """Record a generic computation step."""
        step = StepRecord(name=description, step_type="computation")
        step.computation = {
            "description": description,
            "input_hash": _hash_value(input),
            "output_hash": _hash_value(output),
        }
        step.finalize()
        self._append_step(step)
        return step.id

    def _append_step(self, step: StepRecord) -> None:
        if self._step_stack:
            self._step_stack[-1].children.append(step.id)
        self._steps.append(step)

    def model(self, preset: str) -> ModelClient:
        """Return a ModelClient for recording calls against a named preset."""
        return ModelClient(self, preset)

    def tool(self, name: str) -> ToolRecorder:
        """Return a ToolRecorder for recording calls to a named tool."""
        return ToolRecorder(self, name)

    def add_tag(self, tag: str) -> None:
        self.tags.append(tag)

    # ── Finalization ────────────────────────────────────────────────────
    def finalize(self) -> dict:
        """Finalize the run and persist to .pearity/. Returns the run dict."""
        wall_ms = int((time.monotonic() - self._started) * 1000)
        all_step_ids = [s.id for s in self._steps]
        total_tokens = self._prompt_tokens + self._completion_tokens

        run_id_source = {
            "inputs": self.inputs,
            "config": self.config,
            "step_ids": all_step_ids,
        }
        run_id = _hash_value(run_id_source)

        run_data: dict = {
            "id": run_id,
            "created_at": self.created_at,
            "inputs": self.inputs,
            "config": self.config,
            "steps": all_step_ids,
            "provider_fingerprint": "",
            "parameter_config": {},
            "tool_schema_hash": "",
            "capability_scope": [],
            "timing": {
                "wall_ms": wall_ms,
                "prompt_tokens": self._prompt_tokens,
                "completion_tokens": self._completion_tokens,
                "total_tokens": total_tokens,
                "cost_estimate_usd": self._cost_usd if self._cost_usd > 0 else None,
            },
            "content_hashes": {s.id: s.content_hash for s in self._steps},
            "tags": self.tags,
            "branch": self.branch,
            "status": "complete",
        }

        if not self._pearity_dir.exists():
            print(
                f"[pearity] Warning: .pearity not found at {self._pearity_dir}. "
                "Run `pearity init` first. Run not persisted."
            )
            return run_data

        # Write run manifest
        runs_dir = self._pearity_dir / "runs"
        runs_dir.mkdir(parents=True, exist_ok=True)
        (runs_dir / f"{run_id}.json").write_text(json.dumps(run_data, indent=2))

        # Write step manifests
        for step in self._steps:
            (runs_dir / f"{step.id}.step.json").write_text(
                json.dumps(step.to_dict(), indent=2)
            )

        # Append to index
        index_dir = self._pearity_dir / "index"
        index_dir.mkdir(parents=True, exist_ok=True)
        entry = json.dumps(
            {
                "id": run_id,
                "created_at": self.created_at,
                "branch": self.branch,
                "tags": self.tags,
                "status": "complete",
                "step_count": len(self._steps),
                "total_tokens": total_tokens,
                "cost_estimate_usd": self._cost_usd if self._cost_usd > 0 else None,
            },
            separators=(",", ":"),
        )
        with open(index_dir / "runs.idx", "a") as fh:
            fh.write(entry + "\n")

        # Update branch ref (branch name may contain '/' for namespaced branches)
        ref_file = self._pearity_dir / "refs" / "heads" / self.branch
        ref_file.parent.mkdir(parents=True, exist_ok=True)
        ref_file.write_text(run_id)

        print(
            f"[pearity] Run captured: {run_id[:12]}... "
            f"({len(self._steps)} steps, {total_tokens} tokens)"
        )
        return run_data

    def _store_blob(self, hash_val: str, data: bytes) -> None:
        blob_dir = self._pearity_dir / "objects" / hash_val[:2]
        blob_dir.mkdir(parents=True, exist_ok=True)
        blob_path = blob_dir / f"{hash_val}.gz"
        if not blob_path.exists():
            blob_path.write_bytes(gzip.compress(data))


@contextlib.contextmanager
def run_context(
    inputs: dict[str, Any] | None = None,
    config: dict[str, Any] | None = None,
    branch: str | None = None,
) -> Generator[RunContext, None, None]:
    """Context manager for capturing a run."""
    ctx = RunContext(inputs=inputs, config=config, branch=branch)
    with ctx:
        yield ctx


# Avoid circular imports — import here
from .model import ModelClient  # noqa: E402
from .tool import ToolRecorder  # noqa: E402
