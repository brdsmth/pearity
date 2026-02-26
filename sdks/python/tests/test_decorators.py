"""Tests for the @trace decorator."""
from __future__ import annotations

import pytest

from pearity.decorators import trace
from pearity.core import get_active_run


def test_trace_basic() -> None:
    calls: list[int] = []

    @trace
    def my_func(x: int) -> int:
        calls.append(x)
        return x * 2

    result = my_func(5)
    assert result == 10
    assert calls == [5]


def test_trace_with_options() -> None:
    @trace(name="custom", branch="exp")
    def agent(q: str) -> str:
        return f"ok:{q}"

    assert agent("hi") == "ok:hi"


def test_active_run_inside_trace() -> None:
    captured: list = []

    @trace
    def recording(x: int) -> int:
        captured.append(get_active_run())
        return x

    recording(7)
    assert len(captured) == 1
    assert captured[0] is not None


def test_active_run_cleared_after_trace() -> None:
    @trace
    def fn() -> None:
        pass

    fn()
    assert get_active_run() is None


@pytest.mark.asyncio
async def test_trace_async() -> None:
    @trace
    async def async_fn(q: str) -> str:
        return f"async:{q}"

    result = await async_fn("hello")
    assert result == "async:hello"


def test_trace_preserves_exception() -> None:
    @trace
    def boom() -> None:
        raise ValueError("oops")

    with pytest.raises(ValueError, match="oops"):
        boom()
