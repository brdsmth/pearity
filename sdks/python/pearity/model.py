"""Model client interface for the Pearity Python SDK."""
from __future__ import annotations

from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from .core import RunContext


class ModelClient:
    """
    Records model calls against a named preset in the active RunContext.

    Obtain via ``run.model("preset-name")``::

        with pearity.run_context(...) as run:
            run.model("fast").record(
                request={"messages": [...]},
                response={"content": "..."},
                provider="openai",
                model_id="gpt-4o-mini",
                prompt_tokens=15,
                completion_tokens=30,
            )
    """

    def __init__(self, ctx: RunContext, preset: str) -> None:
        self._ctx = ctx
        self._preset = preset

    def record(
        self,
        request: Any,
        response: Any,
        provider: str = "",
        model_id: str = "",
        fingerprint: str = "",
        prompt_tokens: int = 0,
        completion_tokens: int = 0,
        cost_usd: float = 0.0,
    ) -> str:
        """Record a pre-executed model call (request + response pair)."""
        return self._ctx.record_model_call(
            preset=self._preset,
            request=request,
            response=response,
            provider=provider,
            model_id=model_id,
            fingerprint=fingerprint,
            prompt_tokens=prompt_tokens,
            completion_tokens=completion_tokens,
            cost_usd=cost_usd,
        )
