"""@trace decorator for the Pearity Python SDK."""
from __future__ import annotations

import functools
import inspect
from typing import Any, Callable, TypeVar

from .core import RunContext, _active_run

F = TypeVar("F", bound=Callable[..., Any])


def trace(
    fn: F | None = None,
    *,
    name: str | None = None,
    branch: str = "main",
    tags: list[str] | None = None,
) -> F | Callable[[F], F]:
    """
    Decorator that wraps a function as a Pearity run.

    Usage::

        @pearity.trace
        def my_agent(query: str) -> str:
            ...

        @pearity.trace(name="my-agent", branch="experiment", tags=["v2"])
        async def my_async_agent(query: str) -> str:
            ...

    Inside the decorated function, ``pearity.get_active_run()`` returns
    the active :class:`RunContext`.
    """

    def decorator(f: F) -> F:
        run_name = name or f.__name__

        @functools.wraps(f)
        def sync_wrapper(*args: Any, **kwargs: Any) -> Any:
            inputs = _capture_inputs(f, args, kwargs)
            ctx = RunContext(
                inputs=inputs,
                config={"name": run_name},
                branch=branch,
            )
            if tags:
                ctx.tags.extend(tags)
            token = _active_run.set(ctx)
            try:
                result = f(*args, **kwargs)
                ctx.record_computation("result", input=None, output=result)
                return result
            except Exception as exc:
                ctx.record_computation("error", input=None, output={"error": str(exc)})
                raise
            finally:
                _active_run.reset(token)
                try:
                    ctx.finalize()
                except Exception as e:
                    print(f"[pearity] Warning: failed to finalize run: {e}")

        @functools.wraps(f)
        async def async_wrapper(*args: Any, **kwargs: Any) -> Any:
            inputs = _capture_inputs(f, args, kwargs)
            ctx = RunContext(
                inputs=inputs,
                config={"name": run_name},
                branch=branch,
            )
            if tags:
                ctx.tags.extend(tags)
            token = _active_run.set(ctx)
            try:
                result = await f(*args, **kwargs)
                ctx.record_computation("result", input=None, output=result)
                return result
            except Exception as exc:
                ctx.record_computation("error", input=None, output={"error": str(exc)})
                raise
            finally:
                _active_run.reset(token)
                try:
                    ctx.finalize()
                except Exception as e:
                    print(f"[pearity] Warning: failed to finalize run: {e}")

        if inspect.iscoroutinefunction(f):
            return async_wrapper  # type: ignore[return-value]
        return sync_wrapper  # type: ignore[return-value]

    if fn is not None:
        # Called as @trace (without parentheses)
        return decorator(fn)
    return decorator  # type: ignore[return-value]


def _capture_inputs(f: Callable, args: tuple, kwargs: dict) -> dict:
    try:
        sig = inspect.signature(f)
        bound = sig.bind(*args, **kwargs)
        bound.apply_defaults()
        return dict(bound.arguments)
    except Exception:
        return {"args": list(args), "kwargs": kwargs}
