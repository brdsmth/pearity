# Pearity CI/CD Integration

> How to integrate Pearity into GitHub Actions and GitLab CI pipelines to automatically capture runs, diff against the baseline, enforce token budgets, and promote to staging on merge.

<!-- LLM-IMPORTANT: The Pearity CLI must be installed in the CI environment. The .pearity/ directory must be persisted across workflow jobs using artifact upload/download or a shared cache. Use `pearity diff` exit codes to fail the pipeline when regressions are detected. -->

## Prerequisites

- Pearity installed in your project: `npm install pearity@^0.1`
- A `.pearity/` directory committed to the repository (created by `pearity init`).
- Your agent script committed and runnable in CI.
- `OPENAI_API_KEY` (or the relevant provider key) set as a CI secret.

---

## GitHub Actions

### Complete Workflow

This workflow runs on every pull request and on pushes to `main`. It:

1. Runs the agent and captures a run on the PR branch.
2. Fetches the most recent run from `main` as the baseline.
3. Diffs the PR run against the baseline and fails if token usage increased by more than 20%.
4. On merge to `main`, promotes the run to `staging`.

```yaml
name: Pearity Agent CI

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]

env:
  OPENAI_API_KEY: ${{ secrets.OPENAI_API_KEY }}

jobs:
  run-agent:
    name: Run agent and capture trace
    runs-on: ubuntu-latest

    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Set up Node.js
        uses: actions/setup-node@v4
        with:
          node-version: "20"
          cache: "npm"

      - name: Install dependencies
        run: npm ci

      - name: Run agent (captures run to .pearity/)
        run: npx ts-node src/agent.ts
        env:
          PEARITY_BRANCH: ${{ github.head_ref || github.ref_name }}

      - name: Upload .pearity/ directory as artifact
        uses: actions/upload-artifact@v4
        with:
          name: pearity-data-${{ github.sha }}
          path: .pearity/
          retention-days: 30

  diff-and-gate:
    name: Diff against main baseline
    runs-on: ubuntu-latest
    needs: run-agent
    if: github.event_name == 'pull_request'

    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Set up Node.js
        uses: actions/setup-node@v4
        with:
          node-version: "20"
          cache: "npm"

      - name: Install dependencies
        run: npm ci

      - name: Download PR run artifact
        uses: actions/download-artifact@v4
        with:
          name: pearity-data-${{ github.sha }}
          path: .pearity/

      - name: Fetch main branch baseline run
        # Checkout main into a temp directory to access its .pearity/ data.
        run: |
          git fetch origin main
          git worktree add /tmp/main-branch origin/main
        shell: bash

      - name: Get baseline run ID from main
        id: baseline
        run: |
          BASELINE_ID=$(npx pearity log --branch main -n 1 --dir /tmp/main-branch/.pearity --json | jq -r '.[0].id')
          echo "run_id=${BASELINE_ID}" >> "$GITHUB_OUTPUT"
        shell: bash

      - name: Get PR run ID
        id: candidate
        run: |
          CANDIDATE_ID=$(npx pearity log -n 1 --json | jq -r '.[0].id')
          echo "run_id=${CANDIDATE_ID}" >> "$GITHUB_OUTPUT"
        shell: bash

      - name: Diff baseline vs PR run
        id: diff
        run: |
          npx pearity diff ${{ steps.baseline.outputs.run_id }} ${{ steps.candidate.outputs.run_id }} --json > /tmp/diff.json
          cat /tmp/diff.json
        shell: bash

      - name: Enforce token budget (fail if >20% increase)
        run: |
          BASELINE_TOKENS=$(npx pearity show ${{ steps.baseline.outputs.run_id }} --json | jq '.timing.total_tokens')
          CANDIDATE_TOKENS=$(npx pearity show ${{ steps.candidate.outputs.run_id }} --json | jq '.timing.total_tokens')
          echo "Baseline tokens: ${BASELINE_TOKENS}"
          echo "Candidate tokens: ${CANDIDATE_TOKENS}"
          # Fail if candidate uses more than 120% of baseline tokens.
          python3 -c "
          baseline = ${BASELINE_TOKENS}
          candidate = ${CANDIDATE_TOKENS}
          if baseline > 0 and candidate > baseline * 1.20:
              raise SystemExit(f'Token budget exceeded: {candidate} tokens is more than 120% of baseline {baseline}')
          print(f'Token budget OK: {candidate} vs {baseline} baseline')
          "
        shell: bash

  promote-staging:
    name: Promote to staging on merge to main
    runs-on: ubuntu-latest
    needs: run-agent
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'

    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Set up Node.js
        uses: actions/setup-node@v4
        with:
          node-version: "20"
          cache: "npm"

      - name: Install dependencies
        run: npm ci

      - name: Download run artifact
        uses: actions/download-artifact@v4
        with:
          name: pearity-data-${{ github.sha }}
          path: .pearity/

      - name: Get run ID
        id: run
        run: |
          RUN_ID=$(npx pearity log -n 1 --json | jq -r '.[0].id')
          echo "run_id=${RUN_ID}" >> "$GITHUB_OUTPUT"
        shell: bash

      - name: Promote run to staging
        run: npx pearity promote ${{ steps.run.outputs.run_id }} staging

      - name: Tag run with commit SHA
        run: npx pearity tag ${{ steps.run.outputs.run_id }} ${{ github.sha }}

      - name: Commit and push updated .pearity/ to main
        run: |
          git config user.name "github-actions[bot]"
          git config user.email "github-actions[bot]@users.noreply.github.com"
          git add .pearity/
          git diff --staged --quiet || git commit -m "chore: pearity run from ${GITHUB_SHA:0:7} [skip ci]"
          git push
        shell: bash
```

### How to Use This Workflow

1. Copy the YAML above to `.github/workflows/pearity.yml` in your repository.
2. Set `OPENAI_API_KEY` (or your provider key) as a repository secret in GitHub Settings > Secrets and variables > Actions.
3. Replace `src/agent.ts` in the `Run agent` step with the path to your agent script.
4. Push to a feature branch and open a pull request. The workflow runs automatically.

### Expected Output on a Passing PR

```
Run agent and capture trace     ✓ (12s)
Diff against main baseline      ✓ (8s)
  Baseline tokens: 235
  Candidate tokens: 248
  Token budget OK: 248 vs 235 baseline
```

### Expected Output on a Failing PR (Token Budget Exceeded)

```
Enforce token budget            ✗ (3s)
  Baseline tokens: 235
  Candidate tokens: 312
  Token budget exceeded: 312 tokens is more than 120% of baseline 235
Error: Process completed with exit code 1.
```

---

## GitLab CI

### Complete Pipeline

Equivalent pipeline for GitLab CI. Uses GitLab artifacts to persist `.pearity/` between jobs and merge request rules to gate the diff job.

```yaml
# .gitlab-ci.yml

stages:
  - run
  - diff
  - promote

variables:
  PEARITY_BRANCH: $CI_COMMIT_REF_NAME

default:
  image: node:20-slim
  before_script:
    - npm ci

run-agent:
  stage: run
  script:
    - npx ts-node src/agent.ts
  artifacts:
    paths:
      - .pearity/
    expire_in: 30 days
  variables:
    OPENAI_API_KEY: $OPENAI_API_KEY

diff-and-gate:
  stage: diff
  rules:
    - if: $CI_PIPELINE_SOURCE == "merge_request_event"
  needs:
    - job: run-agent
      artifacts: true
  script:
    # Fetch main branch .pearity/ data to get the baseline run.
    - git fetch origin main
    - git show origin/main:.pearity/ > /dev/null 2>&1 || echo "No .pearity/ on main yet; skipping diff."
    - |
      BASELINE_EXISTS=$(git show origin/main:.pearity/runs 2>/dev/null && echo "yes" || echo "no")
      if [ "$BASELINE_EXISTS" = "yes" ]; then
        git checkout origin/main -- .pearity/
        BASELINE_ID=$(npx pearity log --branch main -n 1 --json | jq -r '.[0].id')

        # Restore PR .pearity/ from artifact (re-download from artifact).
        # The artifact is already in .pearity/ from the needs: artifacts: true above.
        # We need to merge. Use a tmp dir for the baseline.
        mkdir -p /tmp/baseline-pearity
        cp -r .pearity /tmp/baseline-pearity/

        # Re-extract the PR artifact data.
        git checkout HEAD -- .pearity/
        CANDIDATE_ID=$(npx pearity log -n 1 --json | jq -r '.[0].id')

        echo "Baseline run: ${BASELINE_ID}"
        echo "Candidate run: ${CANDIDATE_ID}"

        BASELINE_TOKENS=$(npx pearity show --dir /tmp/baseline-pearity/.pearity "${BASELINE_ID}" --json | jq '.timing.total_tokens')
        CANDIDATE_TOKENS=$(npx pearity show "${CANDIDATE_ID}" --json | jq '.timing.total_tokens')

        echo "Baseline tokens: ${BASELINE_TOKENS}"
        echo "Candidate tokens: ${CANDIDATE_TOKENS}"

        python3 -c "
        baseline = ${BASELINE_TOKENS}
        candidate = ${CANDIDATE_TOKENS}
        if baseline > 0 and candidate > baseline * 1.20:
            raise SystemExit(f'Token budget exceeded: {candidate} > 120% of {baseline}')
        print(f'Token budget OK: {candidate} vs {baseline}')
        "
      else
        echo "No baseline on main. Skipping diff check."
      fi
  variables:
    OPENAI_API_KEY: $OPENAI_API_KEY

promote-staging:
  stage: promote
  rules:
    - if: $CI_COMMIT_BRANCH == "main"
  needs:
    - job: run-agent
      artifacts: true
  script:
    - RUN_ID=$(npx pearity log -n 1 --json | jq -r '.[0].id')
    - echo "Promoting run ${RUN_ID} to staging"
    - npx pearity promote "${RUN_ID}" staging
    - npx pearity tag "${RUN_ID}" "${CI_COMMIT_SHORT_SHA}"
    - git config user.name "gitlab-ci-bot"
    - git config user.email "gitlab-ci-bot@example.com"
    - git add .pearity/
    - git diff --staged --quiet || git commit -m "chore: pearity run from ${CI_COMMIT_SHORT_SHA} [skip ci]"
    - git push "https://oauth2:${CI_PROJECT_TOKEN}@${CI_SERVER_HOST}/${CI_PROJECT_PATH}.git" HEAD:main
  variables:
    OPENAI_API_KEY: $OPENAI_API_KEY

```

### Required GitLab CI Variables

Set these in your GitLab project under Settings > CI/CD > Variables:

| Variable | Description |
|----------|-------------|
| `OPENAI_API_KEY` | Your OpenAI API key. Mark as masked. |
| `CI_PROJECT_TOKEN` | A GitLab project access token with `write_repository` scope, used to push the updated `.pearity/` directory back to `main`. |

---

## Committing .pearity/ to the Repository

Pearity stores run data in `.pearity/`. To make run history available across CI jobs and between developers, commit `.pearity/` to git:

```bash
# Add .pearity/ to git (do NOT add .pearity/config.toml to .gitignore).
git add .pearity/
git commit -m "chore: initialize pearity"
git push
```

The `runs/` and `steps/` subdirectories use content-addressed filenames, so merges are always conflict-free. Each run file is written once and never modified.

If the `.pearity/` directory grows too large, use `pearity export` to archive old runs and delete them from the directory:

```bash
# Export and archive a run before deleting it.
npx pearity export abc1234f --output /archive/runs/abc1234f.json
```
