# Task 1 Simplification Plan — Wave 2: Main Window Shell (4.3 code-simplifier)

> **Scope reviewed:** `src/app/{mod,tempus_deck_app,app_state,tabs,clock,data_dir}.rs`,
> `src/main.rs`, `src/lib.rs`, `Cargo.toml` (commits `cb33794`, `6bae8d3`).
> **Authority:** global plan D1–D12 (FIXED), task plan
> `.kilo/plans/20261209-wave2-task1-main-window-shell.md` §3 (fixed design),
> `.kilo/rules/` (code guidelines #13 no magic values, max-lines, prefer-private).
> **Verdict:** implementation is clean; only ONE low-risk, single-file simplification
> is warranted. Everything else is intentional design — see §3 "do NOT change".

## 1. Simplification steps (implement EXACTLY as written)

### S1 — `src/main.rs`: name the app-title constant and drop the redundant local binding

**Why:** the literal `"TempusDeck"` appears twice (viewport title + `run_native`
app id) — violates the "avoid magic values" guideline; and the creator closure's
intermediate `application` binding adds nothing. Pure refactor: same runtime
behavior, same V1 spec values (title/id remain `TempusDeck`, resizable stays explicit).

**Action:** replace the ENTIRE content of `src/main.rs` with:

```rust
use eframe::egui;

use tempusdeck::app::TempusDeckApp;

const APP_NAME: &str = "TempusDeck";

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|creation_context| Ok(Box::new(TempusDeckApp::new(creation_context)?))),
    )
}
```

Notes for the implementer:
- Do not modify any other file.
- If `cargo fmt --check` fails on the one-line closure expression, run
  `cargo fmt` once in the container and re-inspect the diff — formatting is the
  only permitted drift from the text above.
- The `?` error conversion and the `Box<dyn eframe::App>` coercion are unchanged
  from the current code; if compilation fails, STOP and report the exact error
  (do not switch to `unwrap`/`expect`).

## 2. Gate (mandatory after S1, before any commit)

1. `alpine-vm_vm_status` first.
2. Run:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (generous timeout; exit code is authoritative).
3. Expected: `PASS fmt-check`, `PASS check`, `PASS test`, `PASS clippy`,
   `ALL CHECKS PASSED`, exit 0. No new tests required (no logic change; the
   9 Task-1 tests are untouched).
4. Commit only on a green gate, staging exactly `src/main.rs`
   (suggested message: `refactor(app): name the app title constant in boot wiring`).
   Commit only if the caller's workflow step authorizes it.

## 3. Reviewed and DELIBERATELY KEPT (do not "simplify" these — out of bounds)

| Item | Why it stays |
|---|---|
| `pub` surface in `app_state.rs`/`data_dir.rs`/`clock.rs`/`tabs.rs` (incl. getters used only in tests, e.g. `machine_timezone()`, `database_path()`) | Mandated by task plan §3.2 + §3.3: the lib re-export mechanism is what exempts these items from the dead-code lint; demoting to `pub(crate)`/private FAILS the `clippy -D warnings` gate. Matches the prefer-private rule's "necessary for functionality" exception, documented in-code. |
| `clock.rs` `now_unix()` → private `unix_seconds_of()` split | Sole system-clock call site (D5) + testable mapping (3 tests target the pure fn). Not needless indirection. |
| `data_dir.rs` `boot_data_dir()` → pure `resolve_data_dir()` split | D3: injected env value makes the resolver testable on the Linux container. |
| `tabs.rs` `#[allow(dead_code)]` on `Tab` | `History`/`Settings` variants are matched but not constructed until Task 2's selector row; attribute is precise, documented, and temporary. |
| `tabs.rs` per-tab method bodies (`running`/`history`/`settings`) | D2 module split (Wave 5 layout switching); stubs are fully replaced by Task 2 — extracting a shared "heading + count label" helper now would add indirection to throw away in one task. |
| `app_state.rs` `new()` → `reload_from_db()` call | Reuses the reload path (DRY); the alternative (inline 3× `list_by_state`) duplicates logic that Task 3 re-calls after mutations. |
| `tempus_deck_app.rs` named `app_state` binding before `Ok(Self { … })` | Clearer than inlining; boot reads as a linear recipe. |
| `Cargo.toml` `iana-time-zone = "0.1"` + hand-written `BootError` (no `thiserror`) | D4 decision; no new dependencies allowed in Task 1 scope. |

## 4. Follow-up note for the caller (NOT a Task-1 change, NOT created as a TODO file per rules)

- `src/app/app_state.rs` is **184 lines** and already carries state + boot-error +
  tests. D2 assigns `create_timer`/`apply` to the same file in Task 3, which will
  breach the 200-line cap. When planning Task 3 (4.1b), pre-decide the split now
  documented in the task plan §2a contingency: move `BootError` + impls to
  `src/app/boot_error.rs`. The architect should fold this into the Task 3 plan.

## 5. Completion criteria

- [ ] `src/main.rs` matches §1 S1 exactly (modulo pure `cargo fmt` drift).
- [ ] No other file modified.
- [ ] Container gate `ALL CHECKS PASSED` (exit 0), 9 Task-1 tests still passing.
- [ ] Committed on `feat/wave2-egui-app-shell-tabs` (if authorized), staging only `src/main.rs`.
