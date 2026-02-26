import type { RunContext } from "./core";

export class ModelClient {
  constructor(
    private readonly ctx: RunContext,
    private readonly preset: string
  ) {}

  record(options: {
    request: unknown;
    response: unknown;
    provider?: string;
    modelId?: string;
    fingerprint?: string;
    promptTokens?: number;
    completionTokens?: number;
    costUsd?: number;
  }): string {
    return this.ctx.recordModelCall({ preset: this.preset, ...options });
  }
}
