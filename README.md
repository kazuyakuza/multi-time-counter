# TempusDeck (multi-time-counter)

TempusDeck is a native Windows desktop application written in **Rust** for running
**multiple counting timers simultaneously** — built for people who bill by the hour
and need to track several parallel activities, with full pause/resume history,
local persistence, and optional per-timer hourly rates.

**Attention AI Agents:** Before making any changes, you **must** read and adhere to
[`AGENTS.md`](AGENTS.md). This file contains critical information about the project's
workflow, rules, and architectural standards.

## Table of Contents

- [Key Technologies](#key-technologies)
- [Features](#features)
- [Project Structure](#project-structure)
- [Build Environment (Docker via Alpine VM)](#build-environment-docker-via-alpine-vm)
- [The Critical Workflow](#the-critical-workflow)
- [Agent Models](#agent-models)
- [AI Agents](#ai-agents)
- [How to Start a Task](#how-to-start-a-task)
- [Status & Roadmap](#status--roadmap)
- [License](#license)

## Key Technologies

- **Rust** (toolchain pinned to `rust:1.99.1-bookworm` in the build container) — primary language.
- **egui** — pure Rust immediate-mode GUI; single native executable, no web stack.
- **SQLite via `rusqlite`** — local persistence for timers, events, and settings;
  no cloud, no accounts, no sync.
- **Target**: Windows desktop only (v1).

## Features

- Multiple simultaneous timers, always displayed as **HH:MM:SS**.
- Timer states: started (running) → paused (resumable) → stopped (final); only
  state-valid buttons are shown, with a short debounce against double-clicks.
- Every pause/resume is recorded with its ISO date/time; the full event history is
  visible in a per-timer **info window**.
- Optional **initial time** before start (backdated start).
- Per-timer **timezone** captured at start (running timers keep it even if the
  machine's timezone changes).
- Optional **hourly rate mode**: generic money symbol, default rate, per-timer
  opt-out, immutable rate, live cost next to the start date.
- **Three tabs**: Running / History / Settings.
- Settings: hide/show HH and SS display segments (never both at once),
  vertical/horizontal layout, exit-behavior options.
- Running timers **keep counting while the app is closed**; a periodic checkpoint
  enables crash recovery; on reopen elapsed time is recomputed from timestamps.

See [`.agent/project-info/brief.md`](.agent/project-info/brief.md) for the complete,
authoritative requirements.

## Project Structure

- [`src/`](src/): all application source code (Rust).
- [`docs/`](docs/): documentation files.
- [`.agent/`](.agent/): agent context — [`project-info/`](.agent/project-info/)
  (brief, product, architecture, tech, context), [`todos/`](.agent/todos/) task
  tracking, and the [`project-structure.md`](.agent/project-structure.md) map.
- [`.kilo/`](.kilo/): Kilo Code integration — agents, rules, commands, and
  [`plans/`](.kilo/plans/) implementation plans.
- [`.opencode/`](.opencode/): opencode integration (same agents/commands as
  `.kilo/`, configured via [`opencode.json`](.opencode/opencode.json); rules are
  shared from `.kilo/rules/`).

## Build Environment (Docker via Alpine VM)

All Rust/Cargo commands run **inside a Linux Docker container on the Alpine VM**.
The host machine does **NOT** need Rust or Cargo installed.

- Prerequisites: Alpine VM running with the project shared at `/multi-time-counter`;
  Docker + Compose plugin on the VM; AI agents use the `alpine-vm` MCP
  (`vm_status` first, then commands).
- Container image: `tempusdeck-rust:latest`, built from `rust:1.99.1-bookworm` with
  `rustfmt` + `clippy` + MinGW-w64 x86_64 GNU toolchain + `x86_64-pc-windows-gnu` target.
- Dev checks: `scripts/dev-checks.sh` runs `cargo fmt --check`,
  `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked --
  -D warnings` inside the container; prints one `PASS|FAIL` line per check and a
  final summary; writes a UTC-timestamped log under `logs/checks/` (gitignored).
- Windows `.exe` cross-builds inside the container (Wave 6) to a gitignored `dist/`
  tree; runtime/GUI validation is an operator-run step on Windows.
- Full guide: [`docs/build.md`](docs/build.md) (image build, dev checks, fallback
  commands, lockfile and line-ending policy).
- Windows release guide: [`docs/build-windows.md`](docs/build-windows.md) (planned, Wave 6).

## The Critical Workflow

The project follows a standardized process for task execution. Each step is handled
by a dedicated sub-agent (planner, architector, implementer, code reviewer,
code simplifier, docs specialist, frontend specialist):

```mermaid
graph TD
    Start((Start)) --> Origin{1. Task Origin}
    Origin -- Chat --> CreateTodo[Create TODO file]
    Origin -- TODO File --> GitSetup["2. Git Feature Branch Setup<br/><small>[Implementer]</small>"]
    CreateTodo --> GitSetup
    GitSetup --> VersionUpdate["3. Version Update<br/><small>[Implementer]</small>"]
    VersionUpdate --> Execution[Task Execution Loop]
    subgraph ExecutionProcess [4. Task Execution]
        Execution --> FECheck1{Front-end task?}
        FECheck1 -- Yes --> FESpec["4.1a Front-end Spec<br/><small>[Frontend Specialist]</small>"]
        FECheck1 -- No --> ImplPlan
        FESpec --> ImplPlan["4.1b Implementation Plan<br/><small>[Architector]</small>"]
        ImplPlan --> Implementation["4.2 Implementation<br/><small>[Implementer]</small>"]
        Implementation --> CodeReview["4.3 Code Review<br/><small>[Code Reviewer & Simplifier]</small>"]
        CodeReview -- Fixes Needed --> Fixes["4.3-fix Apply Fixes<br/><small>[Implementer]</small>"]
        Fixes -- Re-review --> CodeReview
        CodeReview -- Approved --> Documentation["4.4 Documentation<br/><small>[Docs Specialist]</small>"]
        Documentation --> FECheck2{Front-end task?}
        FECheck2 -- Yes --> FEVerify["4.5a Front-end Verify<br/><small>[Frontend Specialist]</small>"]
        FECheck2 -- No --> OverallCheck
        FEVerify --> OverallCheck["4.5b Overall Adherence<br/><small>[Architector]</small>"]
        OverallCheck --> TaskCompletion["4.6 Task Completion<br/><small>[Implementer]</small>"]
    end
    TaskCompletion -- More Items --> Execution
    TaskCompletion -- All Items Done --> TodoCompletion["5. TODO File Completion<br/><small>[Implementer]</small>"]
```

For full details, see [`critical-workflow.md`](.kilo/commands/critical-workflow.md).

## Agent Models

The sub-agents are **model-agnostic**: you can assign a different AI model to each
agent in your tool's UI. Recommended starting point:

- **Reasoning-heavy roles** — Planner, Architector, Code Reviewer, Frontend
  Specialist: strongest available model.
- **Execution roles** — Implementer, Code Simplifier, Docs Specialist: fast,
  capable model.

## AI Agents

**All AI agents must read and follow [`AGENTS.md`](AGENTS.md) before any change.**

- [`brief.md`](.agent/project-info/brief.md) — core requirements (source of truth).
- [`product.md`](.agent/project-info/product.md) — product goals, UX, non-goals.
- [`context.md`](.agent/project-info/context.md) — living status log.
- [`architecture.md`](.agent/project-info/architecture.md) — module map and
  boundaries (planning-stage draft until Wave 0/1).
- [`tech.md`](.agent/project-info/tech.md) — stack, container build harness,
  dependency policy.
- [`WORKFLOWS.md`](.agent/WORKFLOWS.md) and [`RULES.md`](.agent/RULES.md) —
  workflows and rules.

Both **Kilo Code** and **opencode** agent setups are supported.

## How to Start a Task

Paste one of the following templates in the chat (works in both Kilo Code and
opencode).

### Option 1: Using a TODO File (Recommended)

1. Create `YYYYMMDD-todo-X.md` inside `.agent/todos/<YYYYMMDD>/` following
   [`docs/how-to-write-todo-files.md`](docs/how-to-write-todo-files.md).
2. Paste into the chat:

```text
full read @AGENTS.md & follow /critical-workflow
do @/.agent/todos/<YYYYMMDD>/<YYYYMMDD>-todo-<number>.md
```

### Option 2: Direct Chat Request

```text
full read @AGENTS.md & follow /critical-workflow
do [Your specific task or request here]
```

The AI agent will ask for your approval before proceeding with plans. To skip
approval prompts, include `Don't request me to approve plans` in the TODO file or
chat request.

## Status & Roadmap

Wave 0 (foundation + container build harness) is **implemented and validated**; the app
implementation is not started. The path to MVP is defined as one TODO file per wave in
[`.agent/todos/20261209/`](.agent/todos/20261209/):

| Wave | TODO file | Scope |
| --- | --- | --- |
| 0 | `20261209-todo-2-wave0-foundation-build-harness.md` | Cargo skeleton, Docker build harness, dev checks, docs/build.md |
| 1 | `20261209-todo-3-wave1-domain-model-persistence.md` | Timer domain model + SQLite persistence |
| 2 | `20261209-todo-4-wave2-app-shell-tabs.md` | egui app shell, tabs, first timer UI |
| 3 | `20261209-todo-5-wave3-timer-lifecycle-ui.md` | Full lifecycle UI, info window, backdating |
| 4 | `20261209-todo-6-wave4-persistence-recovery.md` | Reopen recompute, checkpoint recovery, exit options |
| 5 | `20261209-todo-7-wave5-settings-hourly-rate.md` | Settings tab + hourly rate mode + layout |
| 6 | `20261209-todo-8-wave6-release-packaging.md` | Windows .exe cross-build, zip packaging, MVP v1.0.0 |

Post-MVP (deferred): see the roadmap in [`docs/FUTURE-FEATURES.md`](docs/FUTURE-FEATURES.md).

The [`CHANGELOG.md`](CHANGELOG.md) stays empty until the working MVP (v1.0.0) is
delivered; entries are added only after that milestone.

## License

[MIT](LICENSE) — Copyright (c) 2026 kazuyakuza
