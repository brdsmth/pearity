# Pearity CLI Reference

> Complete reference for every Pearity CLI command, with flags, defaults, and realistic example output.

<!-- LLM-IMPORTANT: The CLI binary is `pearity`. All commands expect a `.pearity/` directory in the current working directory (or the directory specified by --dir). Run `pearity init` first. -->

## Global Flags

These flags apply to every command.

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--dir` | `-d` | `.` | Path to the project directory containing `.pearity/`. |
| `--verbose` | `-v` | `false` | Enable verbose output including debug information. |
| `--help` | `-h` | — | Print help for the command and exit. |

---

## Commands

### pearity init

Initializes a new Pearity project by creating a `.pearity/` directory and a default `config.toml` in the specified path.

**Usage:**

```bash
pearity init [path] [--name <name>]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `path` | No | `.` (current directory) | Directory in which to create `.pearity/`. |
| `--name` | No | Name of the directory | Project name written into `config.toml`. Appears in `pearity log` output and the web UI. |

**Example:**

```bash
pearity init /home/user/my-agent --name my-agent
```

```
Created .pearity/ in /home/user/my-agent
Config written to /home/user/my-agent/.pearity/config.toml
```

**What it creates:**

```
.pearity/
├── config.toml        # Project configuration
├── runs/              # Content-addressed run records
├── steps/             # Content-addressed step records
├── branches/          # Branch pointer files
└── tags/              # Tag pointer files
```

---

### pearity log

Lists captured runs for the project, most recent first.

**Usage:**

```bash
pearity log [--branch <branch>] [--tag <tag>] [-n <count>]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `--branch` | No | All branches | Filter runs to a specific branch name, e.g. `--branch main`. |
| `--tag` | No | No filter | Filter runs to those with a specific tag, e.g. `--tag production`. |
| `-n` | No | `20` | Maximum number of runs to display. |

**Example:**

```bash
pearity log --branch main -n 5
```

```
abc1234f  main  2 minutes ago   3 steps  $0.002300  [eval-passed]
def5678a  main  1 hour ago      2 steps  $0.000900
ghi9012b  main  3 hours ago     4 steps  $0.004100  [production]
jkl3456c  main  yesterday       1 step   $0.000150
mno7890d  main  2 days ago      3 steps  $0.002100  [v1.0.0]
```

**Column descriptions:**

| Column | Description |
|--------|-------------|
| `abc1234f` | First 8 characters of the run's content-addressed SHA-256 ID. |
| `main` | Branch this run is associated with. |
| `2 minutes ago` | Wall-clock time since the run was created. |
| `3 steps` | Number of steps (model calls + tool calls + computations) recorded. |
| `$0.002300` | Estimated cost in USD, summed across all model calls. |
| `[eval-passed]` | Tags attached to the run. Empty if no tags. |

---

### pearity show

Displays the full record for a single run. Use `--steps` to print the step tree, `--json` to emit machine-readable JSON.

**Usage:**

```bash
pearity show <run-id> [--steps] [--json]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id` | Yes | — | Full SHA-256 run ID or a prefix of 7 or more characters. |
| `--steps` | No | `false` | Print the hierarchical step tree below the run summary. |
| `--json` | No | `false` | Emit the run record as JSON on stdout instead of formatted text. |

**Example (default):**

```bash
pearity show abc1234f
```

```
Run:     abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f
Branch:  main
Created: 2024-01-15 10:30:00 UTC (2 minutes ago)
Status:  complete
Steps:   3
Tokens:  150 prompt / 85 completion / 235 total
Cost:    $0.002300
Tags:    eval-passed
Config:  name=my-agent
Inputs:  query="Summarize the Q3 earnings report"
```

**Example (with --steps):**

```bash
pearity show abc1234f --steps
```

```
Run:     abc1234f  my-agent  main
  ├── model_call: "fast" [gpt-4o-mini] (0.6s, 85pt+42ct)
  ├── tool_call:  "web_search" (0.3s)
  └── model_call: "accurate" [gpt-4o] (1.1s, 65pt+43ct)
```

**Example (with --json):**

```bash
pearity show abc1234f --json
```

```json
{
  "id": "abc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234fabc1234f",
  "created_at": "2024-01-15T10:30:00Z",
  "inputs": { "query": "Summarize the Q3 earnings report" },
  "config": { "name": "my-agent" },
  "steps": ["stepid1abc", "stepid2def", "stepid3ghi"],
  "branch": "main",
  "tags": ["eval-passed"],
  "status": "complete",
  "timing": {
    "wall_ms": 2100,
    "prompt_tokens": 150,
    "completion_tokens": 85,
    "total_tokens": 235,
    "cost_estimate_usd": 0.0023
  }
}
```

---

### pearity diff

Compares two runs and prints a structured diff of their inputs, configs, step counts, step outputs, and token usage.

**Usage:**

```bash
pearity diff <run-id-a> <run-id-b>
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id-a` | Yes | — | ID (or prefix) of the first (baseline) run. |
| `run-id-b` | Yes | — | ID (or prefix) of the second (candidate) run. |

**Example:**

```bash
pearity diff abc1234f def5678a
```

```
Diff: abc1234f → def5678a

Inputs:
  (unchanged)

Config:
  (unchanged)

Steps: 3 → 2 (-1)
  [0] model_call "fast"        content: changed
  [1] tool_call  "web_search"  content: unchanged
  [2] model_call "accurate"    REMOVED

Tokens:
  prompt:     150 → 92  (-58)
  completion:  85 → 41  (-44)
  total:       235 → 133 (-102)

Cost:
  $0.002300 → $0.000900  (-$0.001400)
```

Changes are displayed as `baseline → candidate`. Removed steps are marked `REMOVED`. Added steps are marked `ADDED`. Unchanged content is labeled `unchanged`. Changed content is labeled `changed` (full content diff is available via the REST API or web UI).

---

### pearity replay

Re-executes a captured run. Three modes control how step outputs are produced.

**Usage:**

```bash
pearity replay <run-id> [--mode frozen|live|hybrid]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id` | Yes | — | ID (or prefix) of the run to replay. |
| `--mode` | No | `frozen` | Replay mode. `frozen`: serve stored step outputs without calling any external APIs. `live`: re-execute all steps against live APIs. `hybrid`: use stored tool call outputs but re-execute model calls live. |

**Example (frozen mode):**

```bash
pearity replay abc1234f --mode frozen
```

```
Replaying run abc1234f in frozen mode...
  [1/3] model_call "fast"       → served from store (85 tokens)
  [2/3] tool_call  "web_search" → served from store
  [3/3] model_call "accurate"   → served from store (43 tokens)
Replay complete. New run: xyz9999a (parent: abc1234f)
```

**Example (live mode):**

```bash
pearity replay abc1234f --mode live
```

```
Replaying run abc1234f in live mode...
  [1/3] model_call "fast"       → live call (91 tokens, $0.000014)
  [2/3] tool_call  "web_search" → live call (0.4s)
  [3/3] model_call "accurate"   → live call (47 tokens, $0.000235)
Replay complete. New run: uvw8888b (parent: abc1234f)
Use `pearity diff abc1234f uvw8888b` to compare.
```

---

### pearity branch

Lists, creates, or deletes branches. Branches are named pointers to runs, exactly like git branches.

**Usage:**

```bash
pearity branch [--list] [--create <name>] [--delete <name>]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `--list` | No | Applied when no other flag is given | List all branches and the run ID each points to. |
| `--create` | No | — | Create a new branch pointing to the most recent run on the current branch. |
| `--delete` | No | — | Delete the named branch. The branch's runs are not deleted. |

**Example (list):**

```bash
pearity branch --list
```

```
* main     abc1234f  (2 minutes ago)
  staging  ghi9012b  (3 hours ago)
  feature  mno7890d  (2 days ago)
```

The `*` marks the current branch (detected from git HEAD).

**Example (create):**

```bash
pearity branch --create staging
```

```
Created branch 'staging' → abc1234f
```

**Example (delete):**

```bash
pearity branch --delete feature
```

```
Deleted branch 'feature'
```

---

### pearity promote

Marks a run as promoted to a named deployment stage (e.g. `staging`, `production`). Promotions create an immutable record of which run was deployed at what time.

**Usage:**

```bash
pearity promote <run-id> <stage>
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id` | Yes | — | ID (or prefix) of the run to promote. |
| `stage` | Yes | — | Stage name, e.g. `staging`, `production`, `canary`. Any string is valid. |

**Example:**

```bash
pearity promote abc1234f production
```

```
Promoted run abc1234f to 'production'
Recorded at: 2024-01-15T10:35:00Z
```

View current promotions:

```bash
pearity log --tag production
```

```
abc1234f  main  5 minutes ago  3 steps  $0.002300  [eval-passed production]
```

---

### pearity tag

Attaches an immutable tag string to a run. Tags can be used to filter runs with `pearity log --tag`.

**Usage:**

```bash
pearity tag <run-id> <tag>
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id` | Yes | — | ID (or prefix) of the run to tag. |
| `tag` | Yes | — | Tag string to attach. Any string is valid. Common conventions: `v1.2.0`, `eval-passed`, `production`, `nightly`. |

**Example:**

```bash
pearity tag abc1234f v1.2.0
```

```
Tagged run abc1234f with 'v1.2.0'
```

```bash
pearity tag abc1234f eval-passed
```

```
Tagged run abc1234f with 'eval-passed'
```

---

### pearity export

Exports a run and all its step data to a self-contained JSON file.

**Usage:**

```bash
pearity export <run-id> [--output <path>]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `run-id` | Yes | — | ID (or prefix) of the run to export. |
| `--output` | No | `<run-id-prefix>.json` in current directory | Path to write the exported JSON file. Use `-` to write to stdout. |

**Example:**

```bash
pearity export abc1234f --output /tmp/run-abc1234f.json
```

```
Exported run abc1234f to /tmp/run-abc1234f.json
  run record:    1 file
  step records:  3 files
  total size:    48 KB
```

Export to stdout for piping:

```bash
pearity export abc1234f --output - | jq '.run.timing.cost_estimate_usd'
```

```
0.0023
```

---

### pearity ui

Starts the Pearity web UI server, which serves the browser-based run explorer and the REST API at `/api`.

**Usage:**

```bash
pearity ui [--port <port>] [--open true|false] [--path <path>]
```

**Flags:**

| Flag | Required | Default | Description |
|------|----------|---------|-------------|
| `--port` | No | `7700` | Port to listen on. |
| `--open` | No | `false` | If `true`, automatically opens the browser to the UI URL after starting. |
| `--path` | No | `.pearity` in current directory | Path to the `.pearity` directory to serve. |

**Example:**

```bash
pearity ui --port 7700 --open true
```

```
Pearity UI running at http://localhost:7700
REST API available at http://localhost:7700/api
Serving data from /home/user/my-agent/.pearity
Press Ctrl+C to stop.
```

The web UI provides:
- A run list with filtering by branch and tag.
- A run detail view with step tree and content inspection.
- A side-by-side diff view for any two runs.
- A replay control panel.
