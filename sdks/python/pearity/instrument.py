"""Auto-instrumentation (monkey-patching) for known AI SDKs."""
from __future__ import annotations

import time
from typing import Any

from .core import get_active_run


def instrument() -> None:
    """
    Auto-patch installed AI SDKs so all calls are captured in the active run.

    Currently patches:
    - ``openai`` (chat completions)
    - ``anthropic`` (messages)

    Call this once at application startup::

        import pearity
        pearity.instrument()
    """
    patch_openai()
    patch_anthropic()


def patch_openai() -> bool:
    """Patch the OpenAI Python SDK. Returns True if successful."""
    try:
        from openai.resources.chat.completions import Completions  # type: ignore[import]
    except ImportError:
        return False

    original = Completions.create

    @_preserve_signature(original)
    def patched_create(self: Any, *args: Any, **kwargs: Any) -> Any:
        start = time.monotonic()
        response = original(self, *args, **kwargs)
        duration_ms = (time.monotonic() - start) * 1000

        run = get_active_run()
        if run is not None:
            try:
                usage = getattr(response, "usage", None)
                prompt_tokens = int(getattr(usage, "prompt_tokens", 0) or 0)
                completion_tokens = int(getattr(usage, "completion_tokens", 0) or 0)
                model_id = str(getattr(response, "model", kwargs.get("model", "")))
                fingerprint = str(getattr(response, "system_fingerprint", "") or "")

                request_dict = {
                    "messages": kwargs.get("messages", []),
                    "model": kwargs.get("model", ""),
                    "temperature": kwargs.get("temperature"),
                    "max_tokens": kwargs.get("max_tokens"),
                }
                try:
                    response_dict = response.model_dump()
                except Exception:
                    response_dict = {"raw": str(response)}

                run.record_model_call(
                    preset=kwargs.get("model", "openai"),
                    request=request_dict,
                    response=response_dict,
                    provider="openai",
                    model_id=model_id,
                    fingerprint=fingerprint,
                    prompt_tokens=prompt_tokens,
                    completion_tokens=completion_tokens,
                )
            except Exception as e:
                print(f"[pearity] Warning: failed to record OpenAI call: {e}")

        return response

    Completions.create = patched_create
    return True


def patch_anthropic() -> bool:
    """Patch the Anthropic Python SDK. Returns True if successful."""
    try:
        from anthropic.resources.messages import Messages  # type: ignore[import]
    except ImportError:
        return False

    original = Messages.create

    @_preserve_signature(original)
    def patched_create(self: Any, *args: Any, **kwargs: Any) -> Any:
        response = original(self, *args, **kwargs)

        run = get_active_run()
        if run is not None:
            try:
                usage = getattr(response, "usage", None)
                prompt_tokens = int(getattr(usage, "input_tokens", 0) or 0)
                completion_tokens = int(getattr(usage, "output_tokens", 0) or 0)
                model_id = str(getattr(response, "model", kwargs.get("model", "")))

                request_dict = {
                    "messages": kwargs.get("messages", []),
                    "model": kwargs.get("model", ""),
                    "system": kwargs.get("system", ""),
                    "max_tokens": kwargs.get("max_tokens", 4096),
                }
                try:
                    response_dict = response.model_dump()
                except Exception:
                    response_dict = {"raw": str(response)}

                run.record_model_call(
                    preset=kwargs.get("model", "anthropic"),
                    request=request_dict,
                    response=response_dict,
                    provider="anthropic",
                    model_id=model_id,
                    fingerprint=f"anthropic:{model_id}",
                    prompt_tokens=prompt_tokens,
                    completion_tokens=completion_tokens,
                )
            except Exception as e:
                print(f"[pearity] Warning: failed to record Anthropic call: {e}")

        return response

    Messages.create = patched_create
    return True


def _preserve_signature(original: Any) -> Any:
    """Decorator that copies docstring/name from original to wrapper."""
    import functools

    def decorator(fn: Any) -> Any:
        return functools.wraps(original)(fn)

    return decorator
