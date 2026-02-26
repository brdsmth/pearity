# Pearity — Web UI Specification

## For: Coding Agent / Implementer

**Version:** 0.1.0-draft
**Parent document:** Pearity Implementation Specification
**Depends on:** `pearity-core` crate (storage, runs, diff, eval, refs)

---

## 1. Overview

Pearity ships a local web UI embedded directly in the CLI binary. No separate install, no Node runtime, no Docker — just `pearity ui` and a browser opens.

**Design reference:** Think GitHub's repository view, but for AI runs instead of commits. Minimal, fast, information-dense.

---

## 2. Delivery Architecture

```
Build time:
  ui/                          # React SPA source (Vite + React + Tailwind)
    src/
    dist/                      # `npm run build` outputs static files here

  crates/pearity-server/
    src/
      server.rs                # Axum HTTP server serves embedded assets + JSON API
      embed.rs                 # rust-embed asset serving + SPA fallback
      routes/                  # API route handlers
```

**How it works:**

1. Frontend is a React SPA built with Vite. Output is static HTML/JS/CSS in `ui/dist/`.
2. At compile time, `rust-embed` (or `include_dir`) embeds `ui/dist/` into the Rust binary as static bytes.
3. `pearity ui` starts an Axum server on localhost that:
   - Serves the embedded static assets at `/`
   - Exposes a JSON REST API at `/api/...`
   - Opens the user's default browser automatically (with `--open` flag or by default)
4. The SPA talks to `/api/...` for all data. No WebSockets needed for v0.

**Result:** Single binary. `pearity ui` just works. Zero runtime dependencies.

---

## 3. CLI Command

```bash
pearity ui                               # Start UI on http://localhost:7700
pearity ui --port 8080                   # Custom port
pearity ui --open                        # Auto-open browser (default: on)
pearity ui --no-open                     # Start server without opening browser
```

**Behavior:**

- Reads `.pearity/` from the current working directory (same as all other CLI commands).
- Binds to `127.0.0.1` only (localhost). No network exposure by default.
- Prints `Pearity UI running at http://localhost:7700` to stdout.
- Runs until Ctrl+C.

---

## 4. Backend API (Axum)

The Axum server exposes a read-mostly JSON API. It reuses `pearity-core` directly — no separate data layer.

### 4.1 Endpoints

```
GET  /api/runs                         # List runs (paginated, filterable)
     ?branch=main
     &tag=v1.0
     &limit=50
     &offset=0
     &sort=created_at:desc

GET  /api/runs/:id                     # Full run detail
GET  /api/runs/:id/steps               # Step tree for a run
GET  /api/runs/:id/steps/:step_id      # Single step detail (model call, tool call, etc.)

GET  /api/diff?a=:id&b=:id             # Diff between two runs
GET  /api/diff?a=:id&b=:id&step=:n     # Diff a specific step

GET  /api/branches                     # List branches
GET  /api/branches/:name               # Branch detail (points to run)
GET  /api/tags                         # List tags
GET  /api/promotions                   # List promotion stages + current run

GET  /api/evals/:run_id                # Eval results for a run
GET  /api/evals/:run_id?suite=:name    # Eval results filtered by suite

POST /api/replay                       # Trigger a replay
     { "run_id": "...", "mode": "frozen|live|hybrid", "re_execute_steps": [...] }

POST /api/promote                      # Promote a run
     { "run_id": "...", "stage": "production" }

GET  /api/stats                        # Dashboard overview stats
     → { total_runs, runs_today, branches, models_used, total_cost_usd }
```

### 4.2 Response Format

All responses use a consistent JSON envelope:

```json
{
  "data": { ... },
  "meta": {
    "total": 1247,
    "offset": 0,
    "limit": 50
  }
}
```

For single-object responses, `meta` is omitted:

```json
{
  "data": { "id": "abc1234...", "branch": "main", ... }
}
```

For errors:

```json
{
  "error": {
    "code": "not_found",
    "message": "Run abc1234 not found"
  }
}
```

### 4.3 Implementation Notes

- All `GET` endpoints are read-only and hit `pearity-core` directly.
- `POST /api/replay` and `POST /api/promote` are thin wrappers around existing core functions.
- Pagination via `limit`/`offset`. Default page size: 50.
- Sort format: `field:asc` or `field:desc`. Default: `created_at:desc`.
- Run IDs can be full SHA-256 or unambiguous prefixes (minimum 7 chars), just like git.

---

## 5. Frontend Architecture

**Stack:** React 18 + Vite + Tailwind CSS + React Router

**No component library.** Keep it lean. Tailwind utility classes only. The UI should feel fast and native, not like a bloated dashboard.

### 5.1 File Structure

```
ui/
├── package.json
├── vite.config.ts
├── tailwind.config.ts
├── tsconfig.json
├── index.html
├── public/
│   └── favicon.svg
└── src/
    ├── main.tsx                       # Entry point
    ├── App.tsx                        # Router + layout shell
    ├── api/
    │   └── client.ts                  # Typed fetch wrapper for /api/* endpoints
    ├── components/
    │   ├── Layout.tsx                 # Sidebar + top bar shell
    │   ├── RunList.tsx                # Paginated run table
    │   ├── RunDetail.tsx              # Single run view with step tree
    │   ├── StepTree.tsx               # Collapsible step tree visualization
    │   ├── StepDetail.tsx             # Model call / tool call detail panel
    │   ├── DiffView.tsx               # Side-by-side diff viewer
    │   ├── DiffSelector.tsx           # Pick two runs to diff
    │   ├── EvalReport.tsx             # Eval results table + pass/fail badges
    │   ├── BranchList.tsx             # Branch + promotion management
    │   ├── DashboardStats.tsx         # Overview stats cards
    │   ├── SearchBar.tsx              # Run search / filter
    │   ├── RunBadges.tsx              # Tags, branch, promotion badges
    │   └── CodeBlock.tsx              # Syntax-highlighted JSON/text viewer
    ├── pages/
    │   ├── Dashboard.tsx              # Landing page: stats + recent runs
    │   ├── Runs.tsx                   # Run explorer (list + filters)
    │   ├── RunPage.tsx                # Single run detail page
    │   ├── DiffPage.tsx               # Diff comparison page
    │   ├── EvalsPage.tsx              # Eval results page
    │   └── BranchesPage.tsx           # Branch + promotion management
    └── utils/
        ├── format.ts                  # Date, hash truncation, cost formatting
        └── diff.ts                    # Client-side diff rendering helpers
```

### 5.2 API Client

```typescript
// ui/src/api/client.ts

const BASE = '/api';

interface PaginatedResponse<T> {
  data: T[];
  meta: { total: number; offset: number; limit: number };
}

interface SingleResponse<T> {
  data: T;
}

export const api = {
  // Runs
  listRuns: (params?: { branch?: string; tag?: string; limit?: number; offset?: number }) =>
    fetch(`${BASE}/runs?${new URLSearchParams(params)}`).then(r => r.json()) as Promise<PaginatedResponse<Run>>,

  getRun: (id: string) =>
    fetch(`${BASE}/runs/${id}`).then(r => r.json()) as Promise<SingleResponse<RunDetail>>,

  getSteps: (runId: string) =>
    fetch(`${BASE}/runs/${runId}/steps`).then(r => r.json()) as Promise<SingleResponse<Step[]>>,

  getStep: (runId: string, stepId: string) =>
    fetch(`${BASE}/runs/${runId}/steps/${stepId}`).then(r => r.json()) as Promise<SingleResponse<StepDetail>>,

  // Diff
  getDiff: (a: string, b: string, step?: string) =>
    fetch(`${BASE}/diff?a=${a}&b=${b}${step ? `&step=${step}` : ''}`).then(r => r.json()) as Promise<SingleResponse<RunDiff>>,

  // Branches & Tags
  listBranches: () => fetch(`${BASE}/branches`).then(r => r.json()),
  listTags: () => fetch(`${BASE}/tags`).then(r => r.json()),
  listPromotions: () => fetch(`${BASE}/promotions`).then(r => r.json()),

  // Evals
  getEvals: (runId: string, suite?: string) =>
    fetch(`${BASE}/evals/${runId}${suite ? `?suite=${suite}` : ''}`).then(r => r.json()),

  // Actions
  replay: (runId: string, mode: 'frozen' | 'live' | 'hybrid', reExecuteSteps?: string[]) =>
    fetch(`${BASE}/replay`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ run_id: runId, mode, re_execute_steps: reExecuteSteps }),
    }).then(r => r.json()),

  promote: (runId: string, stage: string) =>
    fetch(`${BASE}/promote`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ run_id: runId, stage }),
    }).then(r => r.json()),

  // Stats
  getStats: () => fetch(`${BASE}/stats`).then(r => r.json()),
};
```

### 5.3 Routing

```typescript
// ui/src/App.tsx
<Routes>
  <Route path="/" element={<Dashboard />} />
  <Route path="/runs" element={<Runs />} />
  <Route path="/runs/:id" element={<RunPage />} />
  <Route path="/diff" element={<DiffPage />} />        {/* ?a=...&b=... */}
  <Route path="/evals/:runId" element={<EvalsPage />} />
  <Route path="/branches" element={<BranchesPage />} />
</Routes>
```

---

## 6. UI Views — Detailed Specs

### A. Dashboard (Landing Page)

**Route:** `/`

Top-level overview. The first thing you see when you open the UI.

```
┌──────────────────────────────────────────────────────────┐
│  PEARITY                                    [Search...]  │
├────────┬─────────────────────────────────────────────────┤
│        │                                                 │
│  Runs  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌──────┐ │
│  Diff  │  │ 1,247   │ │ 14      │ │ 3       │ │$12.48│ │
│  Evals │  │ total   │ │ today   │ │ branches│ │ cost │ │
│  Branch│  └─────────┘ └─────────┘ └─────────┘ └──────┘ │
│        │                                                 │
│        │  Recent Runs                                    │
│        │  ┌────────────────────────────────────────────┐ │
│        │  │ abc1234  main  2m ago  gpt-4o  3 steps $0.│ │
│        │  │ def5678  main  1h ago  claude  7 steps $0.│ │
│        │  │ ...                                        │ │
│        │  └────────────────────────────────────────────┘ │
└────────┴─────────────────────────────────────────────────┘
```

**Data:** `GET /api/stats` + `GET /api/runs?limit=20&sort=created_at:desc`

### B. Run Explorer

**Route:** `/runs`

Paginated table of all runs. Filterable by branch, tag, model, date range.

| Column | Source |
|--------|--------|
| Run ID (truncated hash, clickable) | `run.id` |
| Branch | `run.branch` |
| Tags | `run.tags` (as badges) |
| Model(s) used | Extracted from steps |
| Step count | `run.steps.length` |
| Duration | `run.timing.wall_clock_ms` |
| Cost | `run.timing.total_cost_usd` |
| Created | `run.created_at` (relative time) |
| Status badges | Promoted? Which stage? |

**Filters (top bar):** branch dropdown, tag search, date range, model dropdown.

**Multi-select:** Checkboxes on each row. When 2 runs selected, a "Compare" button appears that navigates to `/diff?a=...&b=...`.

### C. Run Detail + Step Tree

**Route:** `/runs/:id`

Top section: Run metadata (ID, branch, tags, timing, inputs summary, config).

Main section: Collapsible step tree.

```
▼ run abc1234f (7 steps, 1.2s, $0.003)
  ├── ▼ model_call: "generate_summary" [claude-sonnet] (0.8s)
  │       Request: [expandable: shows full prompt]
  │       Response: [expandable: shows full response]
  │       Tokens: 1,247 in / 523 out  Cost: $0.002
  ├── ▶ tool_call: "search" (0.3s)
  └── ▶ model_call: "refine" [gpt-4o] (0.1s)
```

**Clicking a step** opens a detail panel showing:

- Full request payload (syntax-highlighted JSON or rendered messages)
- Full response payload
- Token usage, latency, cost
- Content hash
- Provider + model fingerprint

**For model calls specifically:** Render the messages as a chat-style view (user/assistant turns), not just raw JSON. Raw JSON available as a toggle.

**Action buttons in header:**

- "Replay" → opens modal with mode selection (frozen/live/hybrid)
- "Diff with..." → opens run picker, then navigates to diff view
- "Promote" → opens modal with stage selection

### D. Side-by-Side Diff Viewer

**Route:** `/diff?a=:id&b=:id`

GitHub-style side-by-side diff. Two-panel layout.

```
┌─────────────────────────┬─────────────────────────┐
│  Run abc1234 (baseline) │  Run def5678 (candidate) │
├─────────────────────────┼─────────────────────────┤
│  Config                 │  Config                  │
│  - model: gpt-4         │  + model: gpt-4-turbo    │
│  - temperature: 0.7     │  + temperature: 0.0      │
├─────────────────────────┼─────────────────────────┤
│  Step 1: generate       │  Step 1: generate        │
│  Prompt: [unchanged]    │  Prompt: [unchanged]     │
│  Response:              │  Response:               │
│  - The quick brown fox  │  + The fast brown fox    │
│    jumped over the...   │    leaped over the...    │
├─────────────────────────┼─────────────────────────┤
│  Step 2: search         │  Step 2: search          │
│  [unchanged]            │  [unchanged]             │
└─────────────────────────┴─────────────────────────┘
```

**Diff rendering:**

- Config changes: key-value diff with red/green highlighting.
- Text changes: word-level diff (red strikethrough for removals, green highlight for additions).
- Structural changes: JSON diff with added/removed/modified keys highlighted.
- Unchanged steps: collapsed by default, expandable.

**Header:** Shows both run IDs with swap button. Summary line: "3 steps changed, model upgraded from gpt-4 to gpt-4-turbo, prompt modified in step 2."

**Entry points:** User can select two runs from the Run Explorer (checkboxes → "Compare" button), or navigate directly via URL, or use "Diff with..." from a Run Detail page.

### E. Eval Results Dashboard

**Route:** `/evals/:run_id`

Table of eval results for a specific run.

| Column | Content |
|--------|---------|
| Eval name | `eval.name` |
| Type | assertion / comparison / scoring |
| Result | ✅ Pass / ❌ Fail / Score (0.85) |
| Details | Expandable text |
| Metrics | Key-value pairs if present |
| Baseline | Link to baseline run (for comparisons) |

**For scoring evals:** Show a simple bar or number. No charts library needed for v0 — just colored bars via Tailwind `w-[85%] bg-green-500`.

**Header:** Link back to the run, summary line ("4/5 evals passed, 1 scoring eval avg 0.87").

### F. Branch + Promotion Management

**Route:** `/branches`

Two sections:

**Branches:** Table of branch names → latest run ID → created date. Click run ID to view the run.

**Promotions:** Table of promotion stages (staging, production, etc.) → currently promoted run → promotion date. "Promote" button opens a modal to select a run and stage.

---

## 7. Design Guidelines

### 7.1 Visual Design

- **Color palette:** Neutral grays for chrome. Blue for links/actions. Green for additions/pass. Red for removals/fail. Yellow for warnings.
- **Typography:** System font stack (`-apple-system, BlinkMacSystemFont, "Segoe UI", ...`). Monospace for hashes, code, JSON (`"SF Mono", "Fira Code", "Cascadia Code", monospace`).
- **Density:** Information-dense like GitHub, not spacious like a marketing site. Compact rows, small text where appropriate.
- **Dark mode:** Support via Tailwind `dark:` variants. Respect `prefers-color-scheme`. Toggle in sidebar footer.
- **Responsiveness:** Desktop-first. Minimum supported width: 1024px. Don't waste time on mobile layouts.

### 7.2 Interaction Patterns

- **Loading states:** Skeleton loaders for lists/tables. Spinner for individual data fetches. No blank white screens.
- **Empty states:** Helpful messages when no runs exist yet ("No runs captured yet. Run `pearity run -- <command>` to get started.").
- **Error states:** Inline error messages with retry button. Toast notifications for action results (promote, replay).
- **Navigation:** Sidebar is always visible. Active page highlighted. Breadcrumbs on detail pages.
- **Keyboard shortcuts (nice to have, not v0):** `k`/`j` for up/down in lists, `Enter` to open, `/` to focus search.

### 7.3 Component Guidelines

- **Tables:** Zebra striping via `even:bg-gray-50 dark:even:bg-gray-800`. Sticky header. No horizontal scroll — truncate long values with tooltip on hover.
- **Badges:** Small rounded pills. Branch: blue. Tag: purple. Promoted: green. Model: gray.
- **Code blocks:** Dark background (`bg-gray-900`), light text. Line numbers for long blocks. Copy button.
- **Timestamps:** Relative by default ("2m ago"), full ISO on hover tooltip.
- **Hashes:** Truncated to 7 chars by default, full hash on hover tooltip. Monospace font. Clickable.

---

## 8. Build Pipeline

### 8.1 Development (Hot Reload)

```bash
# Terminal 1: API server
cd crates/pearity-cli && cargo run -- ui   # Axum on :7700

# Terminal 2: Vite dev server with API proxy
cd ui && npm run dev                        # Vite on :5173, proxies /api → :7700
```

**Vite config for dev proxy:**

```typescript
// ui/vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:7700',
        changeOrigin: true,
      },
    },
  },
});
```

### 8.2 Production Build

```bash
cd ui && npm run build        # Outputs to ui/dist/
cargo build --release         # rust-embed bakes ui/dist/ into the binary
```

### 8.3 Embedding in Rust

**rust-embed setup:**

```rust
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "../../ui/dist/"]
struct UiAssets;

// In the Axum server:
async fn serve_ui(path: &str) -> impl IntoResponse {
    match UiAssets::get(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            (StatusCode::OK, [(header::CONTENT_TYPE, mime.as_ref())], file.data.into())
        }
        None => {
            // SPA fallback: serve index.html for all non-API, non-asset routes
            let index = UiAssets::get("index.html").unwrap();
            (StatusCode::OK, [(header::CONTENT_TYPE, "text/html")], index.data.into())
        }
    }
}
```

**Axum router structure:**

```rust
let app = Router::new()
    // API routes
    .nest("/api", api_router())
    // Static assets + SPA fallback
    .fallback(serve_ui);
```

---

## 9. Rust Dependencies for Web UI

| Crate | Purpose |
|-------|---------|
| `axum` | HTTP server framework |
| `rust-embed` | Embed static files in binary |
| `tower-http` | CORS, compression, static file middleware |
| `serde_json` | JSON serialization for API responses |
| `mime_guess` | Content-type detection for static files |
| `open` | Open browser automatically (`open::that("http://localhost:7700")`) |
| `tokio` | Async runtime (already needed for providers) |

---

## 10. `pearity-server` Crate Structure

```
crates/pearity-server/
├── Cargo.toml
└── src/
    ├── lib.rs                     # Public API: start_server(config)
    ├── server.rs                  # Axum server setup, bind, signal handling
    ├── embed.rs                   # rust-embed struct + SPA fallback handler
    ├── response.rs                # Shared response envelope types
    └── routes/
        ├── mod.rs                 # api_router() assembles all routes
        ├── runs.rs                # GET /api/runs, /api/runs/:id, /api/runs/:id/steps
        ├── diff.rs                # GET /api/diff
        ├── evals.rs               # GET /api/evals/:run_id
        ├── branches.rs            # GET /api/branches, /api/tags
        ├── promotions.rs          # GET /api/promotions, POST /api/promote
        ├── replay.rs              # POST /api/replay
        └── stats.rs               # GET /api/stats
```

**Each route handler:**

1. Parses query params / path params / body.
2. Calls `pearity-core` functions directly (injected via Axum state).
3. Wraps result in response envelope.
4. Returns JSON.

---

## 11. Milestones

### M-UI-1: API Server (Week 14-15)

- [ ] `pearity-server` crate with Axum
- [ ] All `GET /api/*` endpoints implemented and returning JSON
- [ ] `POST /api/replay` triggers replay via `pearity-core`
- [ ] `POST /api/promote` triggers promotion via `pearity-core`
- [ ] `GET /api/stats` returns aggregate dashboard data
- [ ] Pagination, filtering, sorting on `/api/runs`
- [ ] CORS configured for local dev (Vite proxy)
- [ ] Consistent error responses
- [ ] **Test:** Seed fixture runs, hit every endpoint, verify response shape

### M-UI-2: Frontend (Week 15-18)

- [ ] Vite + React + Tailwind project scaffolded in `ui/`
- [ ] Typed API client (`ui/src/api/client.ts`)
- [ ] Dashboard page: stats cards + recent runs list
- [ ] Run Explorer: paginated table with branch/tag/model filters
- [ ] Run Detail: metadata header + collapsible step tree
- [ ] Step Detail: chat-style model call view + raw JSON toggle
- [ ] Diff View: side-by-side with word-level highlighting
- [ ] Eval Results: table with pass/fail/score badges
- [ ] Branch + Promotion page: list + promote action
- [ ] Dark mode toggle (respects system preference)
- [ ] Empty states and loading skeletons
- [ ] **Test:** Manual walkthrough of all pages with fixture data

### M-UI-3: Bundling + `pearity ui` Command (Week 18-19)

- [ ] `rust-embed` embeds `ui/dist/` into the CLI binary
- [ ] `pearity ui` starts Axum server and serves embedded SPA
- [ ] SPA fallback: all non-API routes serve `index.html`
- [ ] `--port` flag for custom port (default 7700)
- [ ] `--open` / `--no-open` flags for browser auto-open
- [ ] Single binary works with no Node/npm at runtime
- [ ] **Test:** `cargo build --release`, copy binary to clean machine, `pearity ui` serves the full UI
