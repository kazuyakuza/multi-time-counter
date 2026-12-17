# Wave 5 Task 1 — 4.5b Overall Plan-Adherence Report

- **Workflow step:** Task 1, 4.5b (overall plan adherence; NOT the 4.6 completion step)
- **Date:** 2026-12-17
- **Reviewer scope:** implementation vs `.kilo/plans/20261217-wave5-task1-settings-tab-implementation.md` (the authority), step by step: module boundaries, D1–D4 decisions, boot wiring, commit semantics, test list, file caps — incorporating the 4.5a findings (`20261217-wave5-task1-frontend-verification.md`).
- **Also normative:** TODO Task 1 only (`.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`); the two 4.3 follow-up artifacts (`20261217-wave5-task1-review-fixes.md`, `20261217-wave5-task1-simplification.md`), which are caller-approved amendments consulted to classify later commits.
- **Review method:** read-only. Git log/name-status inspection of `23d1b15`, `2c7378d`, `c6a0ce9`, `cf95dd3`, `b829444`, `127010d`; direct reads of the key sources, tests and the three doc spots cited by 4.5a. No `src/` edits, no gate run, no TODO edit, no commit. This report is the only file written.
- **Working tree note (for the caller):** `.agent/project-info/context.md` (modified) and five untracked `.kilo/plans/` files remain uncommitted — expected until 4.6; nothing here stages them.

---

## 1. Verdict summary

**Overall: ADHERENT in structure, NOT fully adherent in detail — 5 genuine plan violations require one consolidated fix cycle (FE-1 … FE-5, all dispositioned FIX-NOW). No fix touches spec-pinned behavior except FE-1, which restores the plan-pinned per-frame allocation budget; the gate must stay green (356 tests today).**

Verified compliant (independently re-checked against the source in this review, not just taken from 4.5a):

- Module boundaries: `src/settings/` has zero `egui`/`eframe`/`crate::app` hits; `grep ExitBehaviorStore src/` → zero hits; `settings/mod.rs` visibility matches §3.1 with the recorded 4.3 tightening (§3 below); all mandated extractions exist (`tab_action.rs`, `app_state/settings.rs`, `debounce/settings.rs`, `action_drain/settings.rs`); `app/mod.rs` has exactly the five new private `mod` lines, `ExitBehaviorStore` re-export removed, doc comment refreshed.
- D1: `tempusdeck-settings.txt` (`portable_settings.rs:11`), first line exactly `version=1` (`:50`), first-`=` splitting with verbatim values (`:56-59`), malformed/blank lines skipped, unknown keys ignored, CRLF-tolerant read via `text.lines()`, LF canonical write (`encode_portable_text`), temp+rename complete-snapshot replacement with best-effort temp removal (`:63-96`), strict scalar codecs per §2 scalar list.
- D2: pure `resolve_settings_file` exactly as pinned (exe dir → non-blank APPDATA\TempusDeck → `./`, resolution-time only, no write-time fallback — `portable_settings.rs:21-31`); production wiring in `main.rs:74-78,96-100` matches the pinned snippet verbatim.
- D3: `AppSettingsStore::boot` performs one portable read + six DB gets, zero writes (`app_settings_store.rs:58-70`); per-field file > DB > default resolution (`resolve_parts`/`merge_values` + `validated_file_fields`, which implements D3 rule 2 — invalid file value falls to DB — per the approved 4.3 Finding 1 fix); no `SettingsError::PortableRead` variant; `window.geometry` untouched by the store.
- D4: `update` = clone → granular apply → file write first → six sequential DB sets → cache commit only after both (`app_settings_store.rs:79-87`); exact `Display` texts for all three `SettingsError` variants (`:28-37`); no transaction/retry/boot repair.
- Boot wiring: `main.rs` chain matches plan §5 exactly (independent app-settings connection in the former exit slot, between geometry and checkpoint; `AppStateSources.settings_store`; `current_exe_directory()` helper; `ExitBehaviorStore` import gone).
- app/ integration: `settings_tab.rs` fixed order/About/error row exact (S1 factory applied — behavior-identical); `settings_choice_controls.rs` matrix/radios/labels exact with single-section conditions (`let changes = …; if changes`); `settings_hourly_rate.rs` widget set/range/parser/Save predicate exact except FE-1; `action_drain/settings.rs` success/failure handling exact (both outcomes `true`, exit-copy refresh, defaults-only reconcile, failure records `error.to_string()`); `debounce/settings.rs` exactly five gates/ten methods on the shared 300 ms window; `tempus_deck_app.rs` two post-drain repaint sites unchanged (`:159-169`), orientation stays `Vertical` (`:71`), drain struct has the two new borrows (`:84-91`); `tab_action.rs` adds only `UpdateSettings`; `app_state/settings.rs` child exact.
- File caps: near-cap files re-measured — `app_state.rs` 199, `debounce.rs` 200 (at cap — the FE fixes must NOT touch the `debounce.rs` parent), `action_drain.rs` 196, `app_settings_store.rs` 198; all new files comfortably within caps.
- Test list (§6): every pinned test module exists with the pinned scenario names (`app_settings_tests`, `layout_orientation_tests`, `settings/exit_behavior_tests`, `hourly_rate_defaults_tests`, `settings_codec_tests`, `portable_settings_tests` (10), `app_settings_store_tests` (7) + failure split (5), `settings_session_tests` (6), `debounce/settings_tests` (4), `action_drain/settings_tests` (3) + `settings_rate_tests` (3), `settings_choice_controls_tests` (added by approved 4.3 Finding 3)); existing drain-test construction sites all updated with the two new fields.
- TODO Task 1 bullets: all statically satisfied (HH/SS never-both-hidden enforced in UI matrix AND `SegmentVisibility`/`TimeError::BothSegmentsHidden`; orientation value-only selector; four-option exit selector default Notify made effective through the untouched close flow; hourly mode + symbol + rate with explicit Save; About last via `env!("CARGO_PKG_VERSION")` single source occurrence; dual file+SQLite persistence per D1–D4).

## 2. Disposition of the 4.5a deviations and FE items

All five FE items are **genuine plan violations** (not plan-drift, not acceptable local choices): each one contradicts an explicit pinned line of the implementation plan, and the 4.3 review/simplification cycles did not close them. None changes Windows-visible behavior except where the spec itself mandates the change (FE-1 allocation budget only).

| Item | Plan line violated | Verdict | Disposition |
|---|---|---|---|
| **FE-1** R17/V22 — per-frame symbol clone (`settings_hourly_rate.rs:61`), allocating `defaults_candidate()` per frame (`:80-86`), allocating `HourlyRateDefaults::new` (`:19-28`) | Plan §7 + §8 constraints; spec R17 pins owned allocation to accepted Save only | **Genuine violation** (ordinary enabled frames allocate) | **FIX-NOW** (§5.4) |
| **FE-2** R18.6/R21.3-4/V23/V26 — failure test asserts only `starts_with` (`settings_tests.rs:181-182`), never seeds/asserts dirty drafts on failure; no explicit changed-dirty comparison | Plan §6.2 tests 8+10 pin the FULL `SettingsError::to_string()` and dirty-draft retention | **Genuine violation.** Note: the 4.3 review-fix plan Step 8 pinned `starts_with` — that step itself deviated from the implementation plan and is hereby superseded | **FIX-NOW** (§5.5) |
| **FE-3** R21.5/V27 — `rate_snapshot` captures only `(id, state, rate, Vec<EventKind>)` (`settings_tests.rs:77-91`), so timestamps and per-event `at` values are unproven | Plan §6.2 test 10 pins "timestamps and COMPLETE event lists unchanged" | **Genuine violation** | **FIX-NOW** (§5.3) |
| **FE-4** R22/V28 — two 3-arg helpers: `write_temp_and_rename(temp, target, settings)` (`portable_settings.rs:89-96`), `field_differs(before, after, index)` (`app_settings_tests.rs:24-33`) | Max-2-args project rule + plan §8 per-item constraint (§3.7 pinned `write_portable_snapshot` doing the steps itself) | **Genuine violation** | **FIX-NOW** (§5.2) |
| **FE-5** R24/V30 — `architecture.md:22` omits `settings` from the lib export list; `architecture.md:349-357` Data Flow item 5 omits settings success/failure from the immediate-repaint sentence; `project-structure.md:79` claims timestamps/event-list coverage the snapshot does not yet provide | Plan §9 docs updates | **Genuine violation** (incomplete/inaccurate docs commit `127010d`) | **FIX-NOW** (§5.6; item 3 of FE-5 is satisfied automatically by FE-3 — after §5.3 the `project-structure.md:79` wording becomes accurate; re-read the line and only edit it if it still mismatches) |

**Accepted plan-drift (no action, recorded here for the file):**

- `c6a0ce9` Cargo.lock `0.3.0 → 0.4.0` version-entry sync: plan §11 said "Cargo.lock untouched", which was internally inconsistent with the pre-committed `a6971eb` Cargo.toml bump (`cargo check --locked` requires the sync). No dependency change. Acceptable.
- Two additional fix commits `cf95dd3` / `b829444` beyond the pinned A-then-B semantics: each executes a caller-approved 4.3 artifact (review-fixes; simplification). Commit A `23d1b15` matches its pinned file list exactly; Commit B `2c7378d` additionally staged `src/settings/*` corrections needed to compile (minor staging drift, honest content). Acceptable.
- Test-file splits for the 200-line cap: `app_settings_store_failure_tests.rs`, `action_drain/settings_rate_tests.rs`, `action_drain_repaint_extra_tests.rs` (verbatim relocations), plus `src/settings/test_helpers.rs` (cfg-test dedup, S3) and `settings_choice_controls_tests.rs` (4.3 Finding 3). Acceptable.
- `SettingsSession::defaults_are_valid()` removed (S2 dead-code removal); plan §4.2 pinned the method. Acceptable; the FE fixes below are written against the surviving `defaults_candidate()`.
- `PORTABLE_SETTINGS_FILE_NAME` re-export tightened to `#[cfg(test)] pub(crate)` (S4): plan §3.7 called it `pub` "used by main.rs", which is false — `main.rs:22` imports only `resolve_settings_file`, `AppSettingsStore`, `APPDATA_ENV_NAME`. Tightening correct.
- `validated_file_fields` composes D1 last-duplicate-wins with D3 per-field decode fallback (an invalid LAST occurrence is dropped to DB, never replaced by an earlier duplicate) — approved 4.3 Finding 1; consistent with D3 rule 2.
- Trivial local variations pinned acceptable: `VERSION_KEY`/`TEMP_FILE_EXTENSION` constants, the `with_extension` fallback branch of `temp_path_for`, `Default`-trait impl for `HourlyRateDefaults` (plan §3.4 pinned an inherent `default()` — semantically identical), `DEFAULT_RATE_AMOUNT` constant, `PartialEq` on `AppSettings` (test support), `#[allow(clippy::result_unit_err)]` on the pinned `Result<Self, ()>`.
- `settings_choice_controls.rs` helper-name deviation from plan §4.9's snippet (`hours_toggle_enabled` combines gate+matrix, with `queue_*_change`/`mark_*_change` split): every pinned semantics point (order gate → `add_enabled` → validation → mark → clear → queue; exact matrix) is present. Acceptable local naming/split under the same rules.

## 3. FE-fix consistency assessment

All five fix proposals from 4.5a are consistent with the plan, the TODO and the project rules: they are behavior-preserving (FE-1 changes only the ordinary-frame allocation profile to match the spec-pinned budget; FE-2/FE-3 strengthen test assertions without weakening any; FE-4 is mechanical; FE-5 is docs-only), they respect the caps (checked below), and none expands scope into Tasks 2–4. The §5 fix plan pins the open choices inside them (helper names, snapshot shape, exact assertion technique, file-cap fallback) so the junior implementer has zero judgment calls.

---

## 4. (blank intentionally — numbering continues with the fix plan)

## 5. Consolidated fix plan (ordered; execute in 4.4a/fix cycle)

**Executor:** implementer (junior, 50% restriction). Apply steps 1→6 in order. No scope beyond the pinned edits. No gate run between steps — ONE gate at step 5.

### 5.1 Step 1 — FE-4 (mechanical cap fixes, do first)

1. `src/settings/portable_settings.rs`: in `write_portable_snapshot`, replace the `let result = write_temp_and_rename(&temp, path, settings);` call with its two statements inlined in the same position:
   ```rust
   let result = (|| -> Result<(), io::Error> {
       fs::write(&temp, encode_portable_text(settings))?;
       fs::rename(&temp, path)
   })();
   ```
   or equivalently keep a local `Result` via direct statements before the `if result.is_err()` block (pin whichever stays ≤ 50 body lines; the closure form is preferred). DELETE the `write_temp_and_rename` function entirely. File shrinks 108 → ~102 lines.
2. `src/settings/app_settings_tests.rs`: delete `field_differs(before, after, index)` and add exactly:
   ```rust
   fn changed_field_indices(before: &AppSettings, after: &AppSettings) -> Vec<usize> {
       [
           before.segment_visibility() != after.segment_visibility(),
           before.layout_orientation() != after.layout_orientation(),
           before.exit_behavior() != after.exit_behavior(),
           before.hourly_rate_mode_enabled() != after.hourly_rate_mode_enabled(),
           before.hourly_rate_defaults() != after.hourly_rate_defaults(),
       ]
       .into_iter()
       .enumerate()
       .filter(|(_, differs)| *differs)
       .map(|(index, _)| index)
       .collect()
   }
   ```
   In `settings_update_application_is_granular` replace the `(0..5).filter(|index| field_differs(...))` expression with `let changed = changed_field_indices(&baseline, &candidate);` before the existing `assert_eq!(changed, vec![expected_index]);`.
3. Re-check both files: ≤ 200 lines, ≤ 50-line bodies, ≤ 2 args, depth ≤ 2.

### 5.2 Step 2 — FE-3 (strengthen the rated-timer snapshot; pure test change)

1. `src/app/action_drain/settings_tests.rs`: change `rate_snapshot` to return `Vec<(i64, Timer)>` — map each stored timer to `(stored.id(), stored.timer().clone())`. (`Timer` already derives `Debug, Clone, PartialEq` — verified in `src/domain/timer.rs:7`; this single change makes ids, states, rates, created/started/stopped timestamps and every `TimerEvent::at` value part of the comparison.)
2. The two existing `assert_eq!(rate_snapshot(...), before)` call sites (`settings_rate_tests.rs:75` and the failure test's list assertions, if affected) stay unchanged. Remove the now-unused `EventKind` import from `settings_tests.rs` line 8 (keep the rest).
3. After this step, re-read `.agent/project-structure.md` line 79 (the `settings_rate_tests.rs` bullet): its "ids/states/rates/timestamps/event lists unchanged" wording is now accurate — edit it ONLY if it still mismatches the strengthened snapshot (do not delete the coverage claim).
4. Cap check: `settings_tests.rs` 187 → ~180 lines (snapshot body shrinks). Fine.

### 5.3 Step 3 — FE-1 (non-allocating draft validation; the ONLY production change)

1. `src/settings/hourly_rate_defaults.rs`: single-source the symbol validation — replace the private `is_valid_symbol(symbol: &str)` with a `pub(crate) fn is_valid_symbol_text(text: &str) -> bool { let symbol = text.trim(); !symbol.is_empty() && !symbol.chars().any(char::is_control) }`, and make `HourlyRateDefaults::new` call it with the already-trimmed text (trim stays inside `new` as today). No other change in this file.
2. `src/app/settings_session.rs`: add `use crate::domain::HourlyRate;` plus `use crate::settings::hourly_rate_defaults::is_valid_symbol_text;` — note `is_valid_symbol_text` is a `pub(crate)` fn of a private module, so reach it via the parent re-export: add `pub(crate) use hourly_rate_defaults::is_valid_symbol_text;` to `src/settings/mod.rs` instead, and import from `crate::settings`. Then add:
   ```rust
   /// Non-allocating dirty+valid check for the Save predicate (R17): the owned
   /// candidate is built only when an accepted Save consumes it.
   pub(crate) fn defaults_are_dirty_and_valid(&self, cached: &HourlyRateDefaults) -> bool {
       let trimmed_symbol = self.symbol_draft.trim();
       is_valid_symbol_text(trimmed_symbol)
           && HourlyRate::new(self.rate_draft).is_ok()
           && (trimmed_symbol != cached.symbol() || self.rate_draft != cached.rate().amount())
   }
   ```
   (composition lives in the return expression — single-section-conditions rule satisfied). Also add `pub(crate) fn symbol_draft_mut(&mut self) -> &mut String { &mut self.symbol_draft }` for the renderer borrow.
3. `src/app/settings_hourly_rate.rs`:
   - `render_symbol_editor`: delete the `let mut draft = self.session.symbol_draft().to_string();` and `self.session.set_symbol_draft(draft);` lines; render `egui::TextEdit::singleline(self.session.symbol_draft_mut()).desired_width(ui.available_width())` then `ui.add(editor).labelled_by(label.id);` (the borrow ends at `add` — no aliasing issue).
   - `save_defaults_enabled` becomes exactly:
     ```rust
     fn save_defaults_enabled(&self, cached: &HourlyRateDefaults) -> bool {
         self.debounce.allow_hourly_rate_defaults()
             && self.session.defaults_are_dirty_and_valid(cached)
     }
     ```
   - `mark_defaults_change` keeps using the allocating `defaults_candidate()` — accepted-Save-only allocation is the pinned budget. The rate editor's `let mut rate = self.session.rate_draft();` (a `Copy` f64) stays as is.
4. Tests — extend `src/app/settings_session_tests.rs` (61 → ~100 lines) with exactly four tests, egui-free:
   - `clean_canonical_drafts_are_not_dirty` — fresh session vs `HourlyRateDefaults::default()` → `defaults_are_dirty_and_valid(&cached)` is `false`.
   - `trim_equivalent_drafts_are_not_dirty` — `set_symbol_draft("  ¤ ")` with rate `0.0` → `false`.
   - `changed_symbol_or_rate_are_dirty` — `"€"`+`0.0` → `true`; `"¤"`+`7.5` → `true`.
   - `invalid_drafts_are_not_dirty` — blank symbol, `"a\u{7}b"`, rate `-1.0`, rate `f64::NAN` → all `false` (each case asserts `defaults_are_dirty_and_valid` is `false`; leave the existing `invalid_drafts_are_not_a_candidate` untouched for the owned path).
5. Cap checks: `settings_session.rs` 64 → ~75; `settings_hourly_rate.rs` 103 → ~100; `hourly_rate_defaults.rs` unchanged size; all fine. `src/settings/mod.rs` gains one `pub(crate) use` line (23 → 24).
6. Behavior guard: no queued-action, gate, persistence or rendering semantics change; only ordinary-frame allocations disappear. Failure/dirty drafts and click-time payload copying are untouched.

### 5.4 Step 4 — FE-2 (failure + retention assertions; pure test change)

1. In `settings_failure_records_error_and_requires_followup` (`src/app/action_drain/settings_tests.rs`), BEFORE the drain: seed noncanonical dirty drafts — `session.set_symbol_draft("  € ".to_string()); session.set_rate_draft(7.5);`. AFTER the failure assertions add:
   ```rust
   assert_eq!(drain.settings_session.symbol_draft(), "  € ");
   assert_eq!(drain.settings_session.rate_draft(), 7.5);
   ```
   (dirty drafts byte-for-byte unchanged across a failed unrelated outcome).
2. Replace the `starts_with` assertion (`:181-182`) with exact equality against the real error text, produced the same way the fixture fails: inside the test, build `let mut expected_connection = Connection::open_in_memory().unwrap(); crate::persistence::apply_schema(&mut expected_connection).unwrap(); expected_connection.execute_batch("PRAGMA query_only = ON;").unwrap(); let mut expected_repository = SettingsRepository::new(expected_connection).unwrap();` then
   ```rust
   let expected_error = SettingsError::DatabaseWrite(
       expected_repository
           .set(crate::settings::settings_codec::EXIT_BEHAVIOR_KEY, "close")
           .unwrap_err(),
   )
   .to_string();
   assert_eq!(drain.settings_session.error(), Some(expected_error.as_str()));
   ```
   (`SettingsRepository::set` takes `&mut self` — the binding must be mutable.) Add `use crate::settings::SettingsError;` to the file imports; `Connection`/`SettingsRepository` are already imported.
3. Unrelated-outcome retention for a SUCCESSFUL unrelated update is already proven at session level (`drafts_survive_unrelated_operations`) and at drain level (`settings_rate_tests.rs:35-36` asserts drafts survive the mode-enable success before the defaults success) — extend nothing else. Do NOT weaken any existing assertion (in particular keep the canonical reconciliation assertions in `hourly_defaults_success_reconciles_only_defaults_drafts` intact).
4. Cap fallback (pin): if `settings_tests.rs` would exceed 200 lines after 1–2, move the whole `settings_failure_records_error_and_requires_followup` test plus only its new helper lines into the sibling child `src/app/action_drain/settings_rate_tests.rs` (currently 110 lines, same `use super::*` reach) via its existing `#[path]` declaration — do NOT create a new test file.

### 5.5 Step 5 — FE-5 (docs, after the code/test fixes so descriptions are true)

1. `.agent/project-info/architecture.md` line 22: change the sentence to include `settings`, e.g. "``src/lib.rs` exposes `app`, `domain`, `persistence`, `settings` and `time`." (the boot-chain paragraph that follows is already correct — do not touch it).
2. `.agent/project-info/architecture.md` lines 349–357 (Data Flow item 5): amend the immediate-repaint sentence so the accepted-set is "an accepted Create/Apply, row-moving History Remove, nonempty History Restore, or a drained settings `UpdateSettings` (success OR failure — success changes resolved state, failure changes the inline error)", keeping the existing exclusion sentence for OpenInfo/SaveDetails/dialog-open and the unchanged following-empty-drain/no-busy-loop rule.
3. `.agent/project-structure.md` line 79: after FE-3 it should already be accurate — re-read and edit only if it still overstates or understates the snapshot coverage.
4. Do NOT mark any OP-T1 item done, add no changelog/roadmap entry, make no Task 2/3/4 claim anywhere.

### 5.6 Step 6 — gate, commit, hand-back

1. Re-check every touched file: ≤ 200 lines (`src/app/action_drain/settings_tests.rs` is the pressure point — apply §5.4.4 if needed), ≤ 50-line bodies, ≤ 2 args, depth ≤ 2, no commented-out code.
2. Container gate (Alpine VM; `alpine-vm_vm_status` FIRST; host Cargo prohibited), run exactly:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   Required: exit 0 + `ALL CHECKS PASSED`. Expected test count: 356 + 4 new session tests = 360. Any failure that requires an unpinned design change → STOP and return to the planner.
3. Read `.gitignore`; run `git status`; stage ONLY the files actually touched by steps 1–5 (expected: `src/settings/portable_settings.rs`, `src/settings/app_settings_tests.rs`, `src/settings/hourly_rate_defaults.rs`, `src/settings/mod.rs`, `src/app/settings_session.rs`, `src/app/settings_session_tests.rs`, `src/app/settings_hourly_rate.rs`, `src/app/action_drain/settings_tests.rs` (+ `settings_rate_tests.rs` only under the §5.4.4 fallback), `.agent/project-info/architecture.md`, `.agent/project-structure.md`). NEVER stage `.agent/project-info/context.md` or any untracked `.kilo/plans/` file. Commit once:
   `fix(settings): close adherence gaps in allocations, tests, caps and docs`
   No push (Step 5 of the Critical Workflow only). No TODO edit — 4.6 belongs to a later step.
4. Hand-back summary: list the touched files, the gate result line, and the final line counts of `action_drain/settings_tests.rs` and `settings_hourly_rate.rs`.

### 5.7 Explicit non-goals for the fix cycle

No Task 2 orientation application, no Task 3 rate behavior, no spec label/control/order change, no new dependency, no `debounce.rs` parent edit (it sits at exactly 200 lines and needs none), no `AppSettingsStore`/D1–D4 semantics change, no gate-expiry animation, no modal, no TODO/context.md/plan-file edits.
