# Task 2 Code-Simplification Plan (Step 4.3 — code-simplifier)

- Workflow step: **4.3** for Task 2 of `.agent/todos/20261214/20261214-todo-1.md`
  (branch `feat/operator-feedback-batch`, implementation UNCOMMITTED in working tree).
- Inputs reviewed: full working-tree diff of the seven Task 2 files, plus
  `.kilo/plans/20261214-feedback-task2-card-restyle.md` and
  `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md` (R1–R20).
- Target implementer: junior (50% restriction). Every step below is fully
  specified — execute exactly, no judgment calls, no additional changes.
- Locked (DO NOT touch, per plan §0/spec R2/R5/R11/R13): the five style
  constants and all frozen constants, the `format_human_utc` contract and its
  seven R18 tests, the glyph strings U+23F8/U+25B6/U+23F9 and sizes, the
  debounce gate → `add_enabled` → mark-then-queue order, the `pub(super)`
  visibility of the `iso_fields` helper, all tests in `iso_date_time.rs`.
- Git: NO commit, NO stage, NO push (commit belongs to step 4.6).

## 1. Audit result summary

All seven files PASS the rule audit except one micro-issue (S1) in
`src/app/timer_card.rs`:

| Check | iso_fields.rs | iso_date_time.rs | human_date_time.rs | time/mod.rs | style.rs | timer_card.rs | info_window_details.rs |
|---|---|---|---|---|---|---|---|
| ≤200 lines (total) | 139 ✓ | 179 ✓ | 76 ✓ | 17 ✓ | 117 ✓ | 165 ✓ | 95 ✓ |
| ≤50 lines/method body | ✓ (max 16: `utc_fields_from_unix_seconds`) | ✓ | ✓ | n/a | `apply` 22 ✓ | ✓ (max 11) | ✓ (max 17) |
| nesting depth ≤2 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ (`render_counter_row` = closure→closure, level 2 max) | ✓ |
| ≤2 params (+`self`) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ (`render_stopped_row(ui, timer)` = 2) |
| single-section booleans | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| private-by-default new items | `pub(super)` per spec R6 ✓ | ✓ | `pub` fn per spec R5 ✓ | ✓ | `pub` consts per spec R2 ✓ | ✓ | ✓ |
| no commented code / dead code | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

The `utc_fields_from_unix_seconds` extraction is clean and minimal: it is the
exact former inline body of `format_iso_utc` (same `div_euclid`/`rem_euclid`/
unit-constant/`civil_date_from_days` decomposition), 1 param, 1 return, depth 1,
no logic beyond moving 8 computation lines + struct construction. The
`format_iso_utc` refactor is minimal (helper call + `format!` on fields; import
shrink is correct — no unused imports remain). Both stay AS-IS.

## 2. Single accepted simplification (S1)

**File (only one touched): `src/app/timer_card.rs`**
**Change:** move `stopped_row_text` and `timestamp_label` out of
`impl TimerCard<'_>` and make them private free functions at the end of the
file, next to the existing free helpers (`lifecycle_button`, `action_glyph`,
`action_label`).

**Why:**
- `stopped_row_text(&self, timer: &Timer)` never uses `self` — the receiver is
  unused and misleading (the file's plan Step 6.8 already established the
  free-helper convention; Step 6.5's `timestamp_label` was already drafted as a
  free function, the implementation made it an associated `Self::` fn).
- No behavior change; everything stays private; removes 2 hidden couplings
  to `TimerCard` where none is needed.

### Edit A — replace the `render_timestamps` body and delete the two associated fns

Find exactly (current lines 97–116):

```rust
        ui.label(Self::timestamp_label(format!(
            "From: {}",
            format_human_utc(timer.started_at())
        )));
        if let TimerState::Stopped = timer.state() {
            ui.label(Self::timestamp_label(self.stopped_row_text(timer)));
        }
    }

    fn stopped_row_text(&self, timer: &Timer) -> String {
        let stop_text = timer
            .stopped_at()
            .map(format_human_utc)
            .unwrap_or_else(|| "-".to_string());
        format!("To: {stop_text}")
    }

    fn timestamp_label(text: String) -> egui::RichText {
        egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE)
    }
```

Replace with exactly:

```rust
        ui.label(timestamp_label(format!(
            "From: {}",
            format_human_utc(timer.started_at())
        )));
        if let TimerState::Stopped = timer.state() {
            ui.label(timestamp_label(stopped_row_text(timer)));
        }
    }
```

(The `fn render_timestamps` signature line above this block and the
`fn render_action_button` line below it stay untouched.)

### Edit B — append the two free functions at the very end of the file

After the closing brace of `fn action_label(...)` (current EOF, line 165),
append exactly:

```rust

fn stopped_row_text(timer: &Timer) -> String {
    let stop_text = timer
        .stopped_at()
        .map(format_human_utc)
        .unwrap_or_else(|| "-".to_string());
    format!("To: {stop_text}")
}

fn timestamp_label(text: String) -> egui::RichText {
    egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE)
}
```

Function bodies are copied VERBATIM from the removed code (only the signature
loses `&self`/`Self::` and indentation drops by 4 spaces). No import changes
are needed (`Timer`, `format_human_utc`, `style` are all already imported and
still used).

### Edit C — no other edits anywhere

Do NOT reformat, reorder, or "clean up" any other line in any of the seven
files. Resulting `timer_card.rs` ≈ 154 lines (still ≤ 200 ✓).

## 3. Gate (required after S1, source changed)

Exact procedure from the implementation plan §3 (Alpine VM, container only):

1. `alpine-vm_vm_status` — if not running/SSH-unreachable, STOP and report.
2. `alpine-vm_vm_run_command` with EXACTLY:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (`timeoutMs`: 900000). Exit code is authoritative; success = exit 0 +
   `ALL CHECKS PASSED`.
3. If the fmt step fails:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
   then rerun step 2 and accept rustfmt output unchanged. Never weaken tests.
4. Expect the same pass set as before: 25 `iso_date_time` tests + 7
   `human_date_time` tests + all pre-existing suites.

## 4. Rejected candidates (do NOT implement — recorded for the reviewer)

- **R-1 Cross-renderer From/To duplication (`timer_card.rs` ↔
  `info_window_details.rs`):** both build `"From: {human}"` and the stop-text
  expression `stopped_at().map(format_human_utc).unwrap_or_else(|| "-")`.
  REJECT: the sites are NOT identical — the card wraps text in a 16-pt
  `RichText` (`timestamp_label`), the info window labels at Body size
  (spec R9 pins the 16-pt constant as card-only); extracting a shared helper
  would create a new cross-module `pub(super)` API between sibling renderer
  files, outside spec R1's frozen file/contract scope, and would save only ~4
  trivial lines. The plan intentionally authored both renderers separately
  (Steps 6.5 and 7.3).
- **R-2 Double `action_label(action)` call in `render_action_button`:** bound
  local would save one `&'static str` match arm — negligible cost, verbatim
  plan Step 6.7 shape; local binding adds a line without complexity gain.
  KEEP AS-IS.
- **R-3 Anything else:** none found. The `pub(super)` helper, formatter,
  style additions, mod re-export and info-window edits are already minimal.

## 5. Completion report (implementer returns)

- File changed: only `src/app/timer_card.rs` (`git status --porcelain` must
  show the same seven Task-2 files, none added).
- `grep -n "Self::timestamp_label\|fn stopped_row_text(&self" src/app/timer_card.rs`
  returns NOTHING.
- Gate exit 0 + `ALL CHECKS PASSED`.
- No commit, no staging, no push.
