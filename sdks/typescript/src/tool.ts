import type { RunContext } from "./core";

export class ToolRecorder {
  constructor(
    private readonly ctx: RunContext,
    private readonly name: string
  ) {}

  async call<R>(
    fn: (...args: unknown[]) => Promise<R> | R,
    ...args: unknown[]
  ): Promise<R> {
    const start = Date.now();
    const result = await fn(...args);
    this.ctx.recordToolCall({
      name: this.name,
      request: { args },
      response: result,
      durationMs: Date.now() - start,
    });
    return result;
  }

  record(options: {
    request: unknown;
    response: unknown;
    durationMs?: number;
  }): string {
    return this.ctx.recordToolCall({ name: this.name, ...options });
  }
}
