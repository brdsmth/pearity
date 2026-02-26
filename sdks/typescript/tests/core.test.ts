import { describe, it, expect, beforeEach } from "@jest/globals";
import * as fs from "fs";
import * as path from "path";
import * as os from "os";
import { RunContext } from "../src/core";

function makeTmpPearityDir(): string {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "pearity-ts-test-"));
  const pd = path.join(tmp, ".pearity");
  for (const sub of ["objects", "runs", "refs/heads", "refs/tags", "refs/promotions", "index"]) {
    fs.mkdirSync(path.join(pd, sub), { recursive: true });
  }
  return pd;
}

describe("RunContext", () => {
  let pearityDir: string;

  beforeEach(() => {
    pearityDir = makeTmpPearityDir();
  });

  it("captures a basic run and writes to disk", async () => {
    const ctx = new RunContext({ inputs: { query: "hello" }, pearityDir });
    ctx.recordComputation("step1", { x: 1 }, { y: 2 });
    const run = await ctx.finalize();

    expect(run.status).toBe("complete");
    expect(run.steps).toHaveLength(1);
    expect(run.inputs).toEqual({ query: "hello" });

    const runFiles = fs.readdirSync(path.join(pearityDir, "runs"))
      .filter((f) => f.endsWith(".json") && !f.includes(".step."));
    expect(runFiles).toHaveLength(1);

    const saved = JSON.parse(fs.readFileSync(path.join(pearityDir, "runs", runFiles[0]), "utf8"));
    expect(saved.id).toBe(run.id);
  });

  it("produces deterministic run IDs for identical inputs", async () => {
    const make = async (): Promise<string> => {
      const ctx = new RunContext({ inputs: { q: "test" }, config: { name: "det" }, pearityDir });
      ctx.recordComputation("step", { a: 1 }, { b: 2 });
      return (await ctx.finalize()).id;
    };
    expect(await make()).toBe(await make());
  });

  it("accumulates token counts", async () => {
    const ctx = new RunContext({ pearityDir });
    ctx.recordModelCall({
      preset: "fast",
      request: { messages: [{ role: "user", content: "hi" }] },
      response: { content: "hello!" },
      provider: "openai",
      modelId: "gpt-4o-mini",
      promptTokens: 10,
      completionTokens: 5,
    });
    const run = await ctx.finalize();
    expect(run.timing.prompt_tokens).toBe(10);
    expect(run.timing.completion_tokens).toBe(5);
    expect(run.timing.total_tokens).toBe(15);
  });

  it("records tool calls", async () => {
    const ctx = new RunContext({ pearityDir });
    ctx.recordToolCall({ name: "search", request: { q: "rust" }, response: ["r1"], durationMs: 42 });
    const run = await ctx.finalize();
    expect(run.steps).toHaveLength(1);
  });

  it("writes branch ref", async () => {
    const ctx = new RunContext({ branch: "experiment", pearityDir });
    ctx.recordComputation("s", undefined, undefined);
    const run = await ctx.finalize();

    const ref = fs.readFileSync(path.join(pearityDir, "refs", "heads", "experiment"), "utf8");
    expect(ref).toBe(run.id);
  });

  it("appends to index", async () => {
    const ctx = new RunContext({ pearityDir });
    ctx.recordComputation("x", 1, 2);
    const run = await ctx.finalize();

    const lines = fs.readFileSync(path.join(pearityDir, "index", "runs.idx"), "utf8")
      .trim().split("\n");
    expect(lines).toHaveLength(1);
    expect(JSON.parse(lines[0]).id).toBe(run.id);
  });
});
