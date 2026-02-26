#!/usr/bin/env python3
"""Generate docs/llms-full.txt by concatenating all doc pages in canonical order."""

import os
import sys

PAGE_ORDER = [
    "quickstart.md",
    "concepts.md",
    "sdk/python.md",
    "sdk/typescript.md",
    "sdk/cli.md",
    "configuration.md",
    "providers.md",
    "integration/langchain.md",
    "integration/llamaindex.md",
    "integration/openai-sdk.md",
    "integration/anthropic-sdk.md",
    "integration/ci-cd.md",
    "api/rest.md",
    "api/data-model.md",
    "examples/basic-agent.md",
    "examples/multi-model.md",
    "examples/eval-pipeline.md",
    "examples/replay-debug.md",
]

docs_dir = sys.argv[1] if len(sys.argv) > 1 else "docs"
output_path = os.path.join(docs_dir, "llms-full.txt")

with open(output_path, "w") as out:
    out.write("# Pearity — Complete Documentation\n")
    out.write("# Generated file. Do not edit directly.\n\n")

    for page in PAGE_ORDER:
        path = os.path.join(docs_dir, page)
        if os.path.exists(path):
            out.write(f"\n{'=' * 60}\n")
            out.write(f"FILE: {page}\n")
            out.write(f"{'=' * 60}\n\n")
            with open(path) as f:
                out.write(f.read())
        else:
            sys.stderr.write(f"WARNING: missing {path}\n")

print(f"Written: {output_path}", file=sys.stderr)
