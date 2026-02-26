"""Pearity — Version control for AI execution traces."""

from .core import RunContext, run_context, get_active_run
from .decorators import trace
from .model import ModelClient
from .tool import ToolRecorder
from .instrument import instrument, patch_openai, patch_anthropic

__version__ = "0.1.0"
__all__ = [
    "RunContext",
    "run_context",
    "get_active_run",
    "trace",
    "ModelClient",
    "ToolRecorder",
    "instrument",
    "patch_openai",
    "patch_anthropic",
]
