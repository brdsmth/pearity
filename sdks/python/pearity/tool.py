"""Tool recorder interface for the Pearity Python SDK."""
from __future__ import annotations

import time
from typing import TYPE_CHECKING, Any, Callable, TypeVar

if TYPE_CHECKING:
    from .core import RunContext

R = TypeVar("R")


class ToolRecorder:
    """
    Records tool calls in the active RunContext.

    Obtain via ``run.tool("tool-name")``::

        result = run.tool("search").call(fn=my_search, query="python docs")
        # or record a pre-executed call:
        run.tool("search").record(request={"query": "..."}, response=[...], duration_ms=42)
    """

    def __init__(self, ctx: RunContext, name: str) -> None:
        self._ctx = ctx
        self._name = name

    def call(self, fn: Callable[..., R], /, **kwargs: Any) -> R:
        """Call *fn* with **kwargs and record the call as a tool step."""
        start = time.monotonic()
        result = fn(**kwargs)
        duration_ms = (time.monotonic() - start) * 1000
        self._ctx.record_tool_call(
            name=self._name,
            request=kwargs,
            response=result,
            duration_ms=duration_ms,
        )
        return result

    def record(
        self,
        request: Any,
        response: Any,
        duration_ms: float = 0.0,
    ) -> str:
        """Record a pre-executed tool call."""
        return self._ctx.record_tool_call(
            name=self._name,
            request=request,
            response=response,
            duration_ms=duration_ms,
        )
