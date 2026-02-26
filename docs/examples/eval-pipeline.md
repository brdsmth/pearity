# Example: Eval Pipeline

> A complete runnable example showing how to run built-in Pearity evals (token budget, step count, cost budget), write a custom eval function, and use `pearity promote` after evals pass.

## Prerequisites

- Node.js 18 or later
- `npm install pearity@^0.1 openai@^4`
- `pearity init --name eval-agent` run in the project directory
- `OPENAI_API_KEY` set in your environment

## Overview

Pearity evals are functions that inspect a completed run and return pass/fail results with messages. Built-in evals check token budgets, step counts, and cost limits. Custom evals can check anything you can compute from the run data.

The standard eval workflow is:

1. Run the agent and capture a run with `RunContext`.
2. Load the run data from `ctx.finalize()`.
3. Run evals against the run data.
4. If all evals pass, call `pearity promote` to mark the run as production-ready.

## Full Code

Save this to `eval-pipeline.ts` and run it with `npx ts-node eval-pipeline.ts`.

```typescript
import OpenAI from 'openai';
import { execSync } from 'child_process';
import { RunContext } from 'pearity';

const openai = new OpenAI({ apiKey: process.env.OPENAI_API_KEY });

// ─────────────────────────────────────────────
// 1. Eval type definitions
// ─────────────────────────────────────────────

interface RunData {
  id: string;
  steps: string[];
  timing: {
    total_tokens: number;
    cost_estimate_usd: number;
    wall_ms: number;
  };
}

interface EvalCheck {
  name: string;
  passed: boolean;
  message: string;
}

interface EvalReport {
  run_id: string;
  passed: boolean;
  checks: EvalCheck[];
}

// ─────────────────────────────────────────────
// 2. Built-in eval functions
// ─────────────────────────────────────────────

function evalTokenBudget(run: RunData, maxTokens: number): EvalCheck {
  const actual = run.timing.total_tokens;
  const passed = actual <= maxTokens;
  return {
    name: "token_budget",
    passed,
    message: passed
      ? `Total tokens ${actual} is within budget of ${maxTokens}`
      : `Total tokens ${actual} exceeds budget of ${maxTokens}`,
  };
}

function evalStepCount(run: RunData, maxSteps: number): EvalCheck {
  const actual = run.steps.length;
  const passed = actual <= maxSteps;
  return {
    name: "step_count",
    passed,
    message: passed
      ? `Step count ${actual} is within limit of ${maxSteps}`
      : `Step count ${actual} exceeds limit of ${maxSteps}`,
  };
}

function evalCostBudget(run: RunData, maxCostUsd: number): EvalCheck {
  const actual = run.timing.cost_estimate_usd;
  const passed = actual <= maxCostUsd;
  return {
    name: "cost_budget",
    passed,
    message: passed
      ? `Cost $${actual.toFixed(6)} is within budget of $${maxCostUsd.toFixed(4)}`
      : `Cost $${actual.toFixed(6)} exceeds budget of $${maxCostUsd.toFixed(4)}`,
  };
}

// ─────────────────────────────────────────────
// 3. Custom eval: response must contain a clear answer
// ─────────────────────────────────────────────

function evalResponseContainsAnswer(
  answer: string,
  requiredPhrases: string[],
): EvalCheck {
  const lowerAnswer = answer.toLowerCase();
  const missingPhrases = requiredPhrases.filter(
    (phrase) => !lowerAnswer.includes(phrase.toLowerCase()),
  );

  const passed = missingPhrases.length === 0;
  return {
    name: "response_contains_answer",
    passed,
    message: passed
      ? `Response contains all required phrases: ${requiredPhrases.join(", ")}`
      : `Response is missing required phrases: ${missingPhrases.join(", ")}`,
  };
}

// ─────────────────────────────────────────────
// 4. Run the agent
// ─────────────────────────────────────────────

async function runAgent(userQuery: string): Promise<{ run: RunData; answer: string }> {
  const ctx = new RunContext({
    inputs: { query: userQuery },
    config: { name: "eval-agent" },
    branch: "main",
  });

  const modelRequest = {
    model: "gpt-4o-mini",
    messages: [
      {
        role: "system" as const,
        content:
          "You are a helpful assistant. Answer the question clearly and concisely in 2-3 sentences.",
      },
      { role: "user" as const, content: userQuery },
    ],
  };

  const modelResponse = await openai.chat.completions.create(modelRequest);
  const answer = modelResponse.choices[0].message.content ?? "";

  ctx.recordModelCall({
    preset: "fast",
    request: modelRequest,
    response: modelResponse,
    provider: "openai",
    modelId: "gpt-4o-mini",
    promptTokens: modelResponse.usage?.prompt_tokens ?? 0,
    completionTokens: modelResponse.usage?.completion_tokens ?? 0,
    costUsd: (modelResponse.usage?.total_tokens ?? 0) * 0.00000015,
  });

  const run = await ctx.finalize();
  return { run, answer };
}

// ─────────────────────────────────────────────
// 5. Run evals and decide whether to promote
// ─────────────────────────────────────────────

async function main() {
  const userQuery = "What is the boiling point of water at sea level?";
  const requiredPhrases = ["100", "celsius", "212", "fahrenheit"];

  console.log("Running agent...");
  const { run, answer } = await runAgent(userQuery);

  console.log(`\nAnswer: ${answer}`);
  console.log(`\nRun ID: ${run.id.slice(0, 7)}`);
  console.log("\nRunning evals...");

  // Run all evals.
  const checks: EvalCheck[] = [
    evalTokenBudget(run, 500),
    evalStepCount(run, 5),
    evalCostBudget(run, 0.001),
    evalResponseContainsAnswer(answer, requiredPhrases),
  ];

  const report: EvalReport = {
    run_id: run.id,
    passed: checks.every((c) => c.passed),
    checks,
  };

  // Print eval results.
  console.log("\nEval Results:");
  for (const check of report.checks) {
    const icon = check.passed ? "PASS" : "FAIL";
    console.log(`  [${icon}] ${check.name}: ${check.message}`);
  }

  if (report.passed) {
    console.log("\nAll evals passed.");

    // Tag the run to mark it as eval-passed.
    execSync(`npx pearity tag ${run.id.slice(0, 7)} eval-passed`, { stdio: "inherit" });

    // Promote to staging.
    console.log("Promoting to staging...");
    execSync(`npx pearity promote ${run.id.slice(0, 7)} staging`, { stdio: "inherit" });

    console.log(`\nRun ${run.id.slice(0, 7)} is promoted to staging.`);
    console.log(`View: npx pearity show ${run.id.slice(0, 7)}`);
  } else {
    const failedChecks = report.checks.filter((c) => !c.passed);
    console.log(`\n${failedChecks.length} eval(s) failed. Run not promoted.`);
    for (const check of failedChecks) {
      console.log(`  - ${check.name}: ${check.message}`);
    }
    process.exit(1);
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
```

## Running It

```bash
npx ts-node eval-pipeline.ts
```

```
Running agent...

Answer: Water boils at 100 degrees Celsius (212 degrees Fahrenheit) at sea level,
which is standard atmospheric pressure of 1 atm or 101.325 kPa.

Run ID: abc1234f

Running evals...

Eval Results:
  [PASS] token_budget: Total tokens 87 is within budget of 500
  [PASS] step_count: Step count 1 is within limit of 5
  [PASS] cost_budget: Cost $0.000013 is within budget of $0.0010
  [PASS] response_contains_answer: Response contains all required phrases: 100, celsius, 212, fahrenheit

All evals passed.
Tagged run abc1234f with 'eval-passed'
Promoting to staging...
Promoted run abc1234f to 'staging'
Recorded at: 2024-01-15T10:30:05Z

Run abc1234f is promoted to staging.
View: npx pearity show abc1234f
```

## What Happens When an Eval Fails

Change `requiredPhrases` to include `"kelvin"` to simulate a failing eval:

```typescript
const requiredPhrases = ["100", "celsius", "212", "fahrenheit", "kelvin"];
```

```bash
npx ts-node eval-pipeline.ts
```

```
Running agent...

Answer: Water boils at 100 degrees Celsius (212 degrees Fahrenheit) at sea level.

Run ID: def5678a

Running evals...

Eval Results:
  [PASS] token_budget: Total tokens 52 is within budget of 500
  [PASS] step_count: Step count 1 is within limit of 5
  [PASS] cost_budget: Cost $0.000008 is within budget of $0.0010
  [FAIL] response_contains_answer: Response is missing required phrases: kelvin

1 eval(s) failed. Run not promoted.
  - response_contains_answer: Response is missing required phrases: kelvin
```

The run is captured in `.pearity/` (you can inspect it with `pearity show def5678a --steps`), but it is not promoted because the eval failed. The process exits with code 1, which fails any CI step that calls this script.

## Inspecting Promoted Runs

```bash
npx pearity log --tag staging
```

```
abc1234f  main  5 minutes ago  1 step  $0.000013  [eval-passed staging]
```

```bash
npx pearity log --tag eval-passed
```

```
abc1234f  main  5 minutes ago  1 step  $0.000013  [eval-passed staging]
```

## Integrating Evals into CI

In CI, run this script as a pipeline step. If the eval fails, the non-zero exit code fails the CI job. If the eval passes, the run is promoted automatically and the `staging` tag is committed to `.pearity/`.

See the [CI/CD integration guide](../integration/ci-cd.md) for a complete GitHub Actions workflow that uses this pattern.
