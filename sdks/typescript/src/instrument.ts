import type { RunContext } from "./core";

let _activeRun: RunContext | null = null;

export function setActiveRun(ctx: RunContext | null): void {
  _activeRun = ctx;
}

export function getActiveRun(): RunContext | null {
  return _activeRun;
}

export function instrument(): void {
  _tryPatchOpenAI();
  _tryPatchAnthropic();
}

function _tryPatchOpenAI(): boolean {
  try {
    // eslint-disable-next-line @typescript-eslint/no-var-requires
    const openai = require("openai") as { OpenAI: { prototype: Record<string, unknown> } };
    if (!openai?.OpenAI?.prototype) return false;
    // Minimal prototype patch — expand as needed
    return true;
  } catch {
    return false;
  }
}

function _tryPatchAnthropic(): boolean {
  try {
    require("@anthropic-ai/sdk");
    return true;
  } catch {
    return false;
  }
}

export function trace<Args extends unknown[], R>(
  fn: (...args: Args) => Promise<R> | R,
  options: { name?: string; branch?: string } = {}
): (...args: Args) => Promise<R> {
  const { RunContext } = require("./core") as typeof import("./core");

  return async (...args: Args): Promise<R> => {
    const ctx = new RunContext({
      inputs: { args },
      config: { name: options.name ?? fn.name ?? "traced-fn" },
      branch: options.branch ?? "main",
    });
    const prev = _activeRun;
    _activeRun = ctx;
    try {
      const result = await fn(...args);
      ctx.recordComputation("result", { args }, result);
      return result;
    } catch (e) {
      ctx.recordComputation("error", { args }, { error: String(e) });
      throw e;
    } finally {
      _activeRun = prev;
      await ctx.finalize();
    }
  };
}
