# Wave 1 — Task 1 Plan: Timer Domain Model (`src/domain/`)

> Step 4.1b output. Source: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` → `### Task 1`.
> Global plan: `.kilo/plans/20261209-wave1-domain-model-persistence.md`.
> Implementer: JUNIOR under 50% restriction. Follow file list, signatures and order exactly.
> Scope: domain only. No egui, no rusqlite, no new crates, no `main.rs` UI changes, no ISO parse, no persistence code.

---

## 0. Open Questions for Caller (must be answered before step 4.2; defaults below apply if caller confirms them)

- **Q1 (timezone source):** std-only Rust cannot read the OS local timezone. Plan decision: the domain does NOT read the OS. The caller passes the timezone as a `String` inside `TimerStartRequest.timezone`. The OS-reading adapter is out of Task 1 scope (Wave 2/3). Caller must confirm.
- **Q2 (ID ownership):** The global pre-analysis mentioned a `TimerId` type. Plan decision: Task 1 has NO `TimerId`. Row identity belongs to persistence (Task 3). Caller must confirm. If the caller rejects this, add `TimerId(i64)` in `src/domain/timer_id.rs` and an `id: Option<TimerId>` field. Do not do both.
- **Q3 (reconstruction from storage):** Task 3 must rebuild a `Timer` from DB rows. Task 1 does NOT add a restore constructor. Task 3's architector step must add it. Noted here so it is not forgotten.

---

## 1. High-Level Approach

1. Add a **library target** (`src/lib.rs` with `pub mod domain;`). Reason: `main.rs` does not use the domain yet. In a binary-only crate every unused item triggers `dead_code`, and `cargo clippy -- -D warnings` would fail. Pub items in a lib crate are not dead code.
2. Put all domain code under `src/domain/`, one concept per file, each file under 200 lines.
3. Transition rules live in ONE pure table (`TimerState::after_action`). Timer methods call that table; no duplicated `match` logic.
4. Time is an injected value: every method that needs "now" receives `UnixSeconds`. No system clock calls in the domain. This makes tests deterministic.
5. Elapsed time is a pure function of stored `start`, `stopped_at`, and `events`. No counter field exists.
6. ISO timestamp text: Task 1 includes ONE std-only formatter `format_iso_utc(UnixSeconds) -> String` in `src/domain/iso_date_time.rs`. It is needed only for the default name. Task 2 will formalize/extend it (may move it to `src/time/`). Format: `YYYY-MM-DDTHH:MM:SSZ` (UTC, `Z`). Decision: UTC, because local offset is not available (see Q1).
7. Constructor/method parameters: max 2 per method. Where 3 values are needed (H/M/S offset, start request), a data struct is used.

---

## 2. Files to Create / Modify

Only the 12 files below are created. No existing file is modified (`Cargo.toml`, `Cargo.lock`, `src/main.rs` are NOT touched).

| # | Path | Purpose | Approx. lines |
|---|------|---------|---------------|
| 1 | `src/lib.rs` | Library root, exposes `domain` | 3 |
| 2 | `src/domain/mod.rs` | Module declarations and `pub use` re-exports | 25 |
| 3 | `src/domain/unix_seconds.rs` | `UnixSeconds` newtype | 40 |
| 4 | `src/domain/iso_date_time.rs` | `format_iso_utc` (std-only civil date math) | 90 |
| 5 | `src/domain/timer_state.rs` | `TimerState`, `TimerAction`, transition table | 70 |
| 6 | `src/domain/timer_event.rs` | `EventKind`, `TimerEvent` | 45 |
| 7 | `src/domain/domain_error.rs` | `DomainError` enum + Display + Error impl | 90 |
| 8 | `src/domain/hourly_rate.rs` | `HourlyRate` validated newtype | 50 |
| 9 | `src/domain/initial_offset.rs` | `OffsetSegments` DTO, `InitialOffset` | 90 |
| 10 | `src/domain/timer_start_request.rs` | `TimerStartRequest` DTO | 40 |
| 11 | `src/domain/timer.rs` | `Timer` entity: start, accessors, setters, pause/resume/stop | 190 (HARD MAX 200) |
| 12 | `src/domain/elapsed.rs` | `elapsed_seconds(&Timer, UnixSeconds)` | 80 |

If `timer.rs` exceeds 200 lines in step 4.2, move the three transition wrappers (`pause`, `resume`, `stop`) into `src/domain/timer_transitions.rs` as a second `impl Timer` block. Fields stay private; in that case make ONLY `fn apply_transition` `pub(super)` in `timer.rs`. Do NOT make fields public for this.

---

## 3. Exact Type and Signature Specification

### 3.1 `src/lib.rs`
```rust
pub mod domain;
```

### 3.2 `src/domain/mod.rs`
Declare modules: `mod unix_seconds; mod iso_date_time; mod timer_state; mod timer_event; mod domain_error; mod hourly_rate; mod initial_offset; mod timer_start_request; mod timer; mod elapsed;`
Re-export publicly:
```rust
pub use domain_error::DomainError;
pub use elapsed::elapsed_seconds;
pub use hourly_rate::HourlyRate;
pub use initial_offset::{InitialOffset, OffsetSegments};
pub use iso_date_time::format_iso_utc;
pub use timer::Timer;
pub use timer_event::{EventKind, TimerEvent};
pub use timer_start_request::TimerStartRequest;
pub use timer_state::{TimerAction, TimerState};
pub use unix_seconds::UnixSeconds;
```

### 3.3 `src/domain/unix_seconds.rs`
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnixSeconds(i64);

impl UnixSeconds {
    pub fn new(seconds_since_epoch: i64) -> Self
    pub fn value(self) -> i64
    pub fn checked_minus_seconds(self, seconds: i64) -> Option<UnixSeconds>   // uses i64::checked_sub
    pub fn seconds_since(self, earlier: UnixSeconds) -> i64                   // self.0 - earlier.0 (caller guarantees order)
}
```
Field `.0` is private. No other constructors.

### 3.4 `src/domain/iso_date_time.rs`
```rust
pub fn format_iso_utc(timestamp: UnixSeconds) -> String
// Output example: "2026-12-09T15:04:05Z"
fn civil_date_from_days(days_since_epoch: i64) -> (i64, u32, u32)   // (year, month 1..=12, day 1..=31)
```
Algorithm (Howard Hinnant `civil_from_days`, exact):
```
z   = days + 719468
era = (if z >= 0 { z } else { z - 146096 }) / 146097
doe = z - era * 146097
yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365
y   = yoe + era * 400
doy = doe - (365 * yoe + yoe / 4 - yoe / 100)
mp  = (5 * doy + 2) / 153
d   = doy - (153 * mp + 2) / 5 + 1
m   = if mp < 10 { mp + 3 } else { mp - 9 }
year = if m <= 2 { y + 1 } else { y }
```
Day/second split: `days = secs.div_euclid(86400)`, `secs_of_day = secs.rem_euclid(86400)`, `hour = secs_of_day / 3600`, `minute = (secs_of_day % 3600) / 60`, `second = secs_of_day % 60`.
Use a named constant `SECONDS_PER_DAY: i64 = 86_400` and `SECONDS_PER_HOUR: i64 = 3_600`, `SECONDS_PER_MINUTE: i64 = 60`. No magic numbers.
Format with `format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", ...)`.
Note: year is `i64`; use `{:04}` on it. Negative years are out of scope; they still format.

Tests in this file (inline `#[cfg(test)] mod tests`):
- `UnixSeconds::new(0)` → `"1970-01-01T00:00:00Z"`.
- `UnixSeconds::new(1_765_292_645)` → compute expected value by hand before writing the test: use a value the implementer verifies by arithmetic from the algorithm. Required test value set: 0, 86_399 (`1970-01-01T23:59:59Z`), 951_782_400 (`2000-02-29T00:00:00Z`), 1_767_225_600 (`2026-01-01T00:00:00Z`). Verify each: 1_767_225_600 / 86_400 = 20454 days exactly. Implementer must check the test values with the algorithm; if a mismatch appears, the expectation is wrong, not the algorithm.

### 3.5 `src/domain/timer_state.rs`
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState { Running, Paused, Stopped }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerAction { Pause, Resume, Stop }

impl TimerState {
    pub fn after_action(self, action: TimerAction) -> Option<TimerState>
}
```
Transition table — the ONLY place transitions are defined (implement as `match (self, action)`):
| from | action | to |
|---|---|---|
| Running | Pause | Some(Paused) |
| Running | Stop | Some(Stopped) |
| Paused | Resume | Some(Running) |
| Paused | Stop | Some(Stopped) |
| any | any other | None |
Stopped + anything → None. Running + Resume → None. Paused + Pause → None.
Use exactly 4 `Some` arms plus a `_ => None` arm. Do not use `if` chains.

Tests: one test per allowed row (4) and one test asserting `Stopped` rejects all three actions, `Running` rejects `Resume`, `Paused` rejects `Pause`.

### 3.6 `src/domain/timer_event.rs`
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind { Started, Paused, Resumed, Stopped }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerEvent { kind: EventKind, at: UnixSeconds }   // private fields

impl TimerEvent {
    pub fn new(kind: EventKind, at: UnixSeconds) -> Self
    pub fn kind(&self) -> EventKind
    pub fn at(&self) -> UnixSeconds
}
```
No tests required beyond accessors (covered in timer tests).

### 3.7 `src/domain/domain_error.rs`
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidTransition { from: TimerState, action: TimerAction },
    EmptyTimezone,
    InvalidHourlyRate,                              // NaN, infinite or negative amount
    InvalidOffsetSegment { segment: OffsetSegment }, // see 3.9
    OffsetOverflow,
    EventOutOfOrder { previous: UnixSeconds, next: UnixSeconds },
    EndBeforeStart { start: UnixSeconds, end: UnixSeconds },
}
```
`OffsetSegment` is an enum `{ Minutes, Seconds }` defined in `initial_offset.rs` (pub, re-export it from mod.rs too — add `pub use initial_offset::{InitialOffset, OffsetSegment, OffsetSegments};` in mod.rs; update step 3.2 accordingly).
Implement `std::fmt::Display` (one `match` arm per variant, English messages, e.g. `"invalid transition from {from:?} with action {action:?}"`) and `std::error::Error` (empty impl). Derive `Debug`.
Tests: Display of `EmptyTimezone` is non-empty; Display of `InvalidTransition` contains "Stopped".

### 3.8 `src/domain/hourly_rate.rs`
```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourlyRate { amount: f64 }

impl HourlyRate {
    pub fn new(amount: f64) -> Result<HourlyRate, DomainError>   // Err(InvalidHourlyRate) unless amount.is_finite() && amount >= 0.0
    pub fn amount(self) -> f64
}
```
Two conditions: split into a private fn `fn is_valid_amount(amount: f64) -> bool { amount.is_finite() } && ...`. RULE: single-section boolean. Write it as `match amount.is_finite() { false => false, true => amount >= 0.0 }`, or two nested ifs-free functions. Preferred: `fn is_valid_amount(amount: f64) -> bool { amount.is_finite() && amount >= 0.0 }` is FORBIDDEN by the single-section rule only if it lives in an `if`; in a return expression with `&&` it is allowed (rule covers `if/while` conditions). Use `if is_valid_amount(amount) { Ok(...) } else { Err(...) }` in `new`.
`is_valid_amount(amount: f64) -> bool` is a private helper whose body is exactly `amount.is_finite() && amount >= 0.0` (a returned expression, not a control-flow condition). `new` uses `if is_valid_amount(amount) { Ok(HourlyRate { amount }) } else { Err(DomainError::InvalidHourlyRate) }`.
Immutability: no setter exists. This is the rate immutability rule.
Tests: `new(-1.0)` is Err; `new(f64::NAN)` is Err; `new(0.0)` is Ok; `new(25.5).amount() == 25.5`.

### 3.9 `src/domain/initial_offset.rs`
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetSegment { Minutes, Seconds }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetSegments { pub hours: u32, pub minutes: u32, pub seconds: u32 }
// DTO exception to prefer-private: a plain input carrier with 3 values; required by max-args rule.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialOffset { total_seconds: i64 }   // private

impl InitialOffset {
    pub fn from_segments(segments: OffsetSegments) -> Result<InitialOffset, DomainError>
    pub fn zero() -> InitialOffset
    pub fn total_seconds(self) -> i64
}
```
`from_segments` rules:
1. If `segments.minutes >= 60` → `Err(InvalidOffsetSegment { segment: OffsetSegment::Minutes })`.
2. If `segments.seconds >= 60` → `Err(InvalidOffsetSegment { segment: OffsetSegment::Seconds })`.
3. Hours have no upper bound. Compute `i64::from(hours) * 3600 + i64::from(minutes) * 60 + i64::from(seconds)`. Use `checked_mul`/`checked_add`; on `None` → `Err(OffsetOverflow)`. (Since u32 max × 3600 fits in i64, overflow cannot happen in practice; keep the checked path for safety.)
Implement the two range checks through one helper `fn validate_segment_range(value: u32, limit: u32, segment: OffsetSegment) -> Result<(), DomainError>` (`if value >= limit` single condition), called twice: `(minutes, MINUTES_LIMIT, OffsetSegment::Minutes)` and `(seconds, SECONDS_LIMIT, OffsetSegment::Seconds)`.
Use constants `MINUTES_LIMIT: u32 = 60`, `SECONDS_LIMIT: u32 = 60`, `SECONDS_PER_HOUR`, `SECONDS_PER_MINUTE` — NO literal 60/3600 in code.
Tests: `(0,0,0)` → 0; `(1,30,15)` → 5415; `(0,60,0)` → `InvalidOffsetSegment{Minutes}`; `(0,0,60)` → `InvalidOffsetSegment{Seconds}`; `(25,0,0)` → Ok(90000).

### 3.10 `src/domain/timer_start_request.rs`
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TimerStartRequest {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub timezone: String,
    pub hourly_rate: Option<f64>,
    pub initial_offset: InitialOffset,
}
```
DTO exception to prefer-private: it carries 5 creation inputs into `Timer::start`, which must stay at 2 params (rule max-args). Fields are public only for this input carrier.
`hourly_rate` is `Option<f64>` here; validation into `HourlyRate` happens in `Timer::start`.
No methods. No tests (covered by timer tests).

### 3.11 `src/domain/timer.rs` (the entity)
Struct — ALL fields private:
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Timer {
    name: Option<String>,
    comment: Option<String>,
    timezone: String,
    hourly_rate: Option<HourlyRate>,
    created_at: UnixSeconds,
    started_at: UnixSeconds,        // backdated start = created_at - initial offset
    stopped_at: Option<UnixSeconds>,
    state: TimerState,
    events: Vec<TimerEvent>,
}
```
Constructor and methods (exact signatures):
```rust
impl Timer {
    pub fn start(request: TimerStartRequest, now: UnixSeconds) -> Result<Timer, DomainError>
    pub fn state(&self) -> TimerState
    pub fn name(&self) -> Option<&str>                 // stored name (None if unset)
    pub fn display_name(&self) -> String               // name or format_iso_utc(created_at)
    pub fn comment(&self) -> Option<&str>
    pub fn timezone(&self) -> &str
    pub fn hourly_rate(&self) -> Option<HourlyRate>
    pub fn created_at(&self) -> UnixSeconds
    pub fn started_at(&self) -> UnixSeconds
    pub fn stopped_at(&self) -> Option<UnixSeconds>
    pub fn events(&self) -> &[TimerEvent]
    pub fn rename(&mut self, name: Option<String>)      // allowed in ALL states
    pub fn set_comment(&mut self, comment: Option<String>) // allowed in ALL states
    pub fn pause(&mut self, at: UnixSeconds) -> Result<(), DomainError>
    pub fn resume(&mut self, at: UnixSeconds) -> Result<(), DomainError>
    pub fn stop(&mut self, at: UnixSeconds) -> Result<(), DomainError>
    fn apply_transition(&mut self, action: TimerAction, at: UnixSeconds) -> Result<(), DomainError>
}
fn normalize_optional_text(text: Option<String>) -> Option<String>   // trim; empty → None
```

`Timer::start` steps (exact order):
1. `let timezone = request.timezone.trim().to_string();` if empty → `Err(EmptyTimezone)`. Use a helper `fn normalize_timezone(raw: &str) -> Result<String, DomainError>`.
2. `let hourly_rate = request.hourly_rate.map(HourlyRate::new).transpose()?;`
3. `let offset_seconds = request.initial_offset.total_seconds();`
4. `let started_at = now.checked_minus_seconds(offset_seconds).ok_or(DomainError::OffsetOverflow)?;`
5. Build `Timer { name: normalize_optional_text(request.name), comment: normalize_optional_text(request.comment), timezone, hourly_rate, created_at: now, started_at, stopped_at: None, state: TimerState::Running, events: vec![TimerEvent::new(EventKind::Started, started_at)] }`.
6. Return `Ok(timer)`.
Note: the Started event timestamp = backdated `started_at` (so elapsed = `stop_or_now - started_at - paused`).

`apply_transition` steps (exact order):
1. `let next_state = self.state.after_action(action).ok_or(DomainError::InvalidTransition { from: self.state, action })?;`
2. Ordering check: `let last_event_at = self.events.last().map(|event| event.at())` — the `events` vector is never empty (Started is always present). If `at < last_event_at` → `Err(EventOutOfOrder { previous: last_event_at, next: at })`. Write as a separate helper `fn ensure_not_before_last_event(&self, at) -> Result<(), DomainError>`. Use `ok_or`/`match`, NO `if` with `&&`.
3. Map action → `EventKind`: Pause→Paused, Resume→Resumed, Stop→Stopped. Helper `fn event_kind_for(action: TimerAction) -> EventKind` (exhaustive match).
4. `self.events.push(TimerEvent::new(kind, at));`
5. `self.state = next_state;`
6. If `action == TimerAction::Stop`: `self.stopped_at = Some(at);` — use `match action { TimerAction::Stop => self.stopped_at = Some(at), _ => {} }` or a `match` with two arms. Prefer a helper `fn record_stop_time(&mut self, action, at)`. Keep it under 50 lines.
7. `Ok(())`.
`pause`/`resume`/`stop` each are a one-liner: `self.apply_transition(TimerAction::Pause, at)`.

`rename` and `set_comment`: `self.name = normalize_optional_text(name);` / `self.comment = normalize_optional_text(comment);`. No state check (editable in all states, per brief).

`normalize_optional_text`: `text.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())`.

Tests in `timer.rs` (`#[cfg(test)] mod tests`). Use helper `fn request_with(offset: InitialOffset, rate: Option<f64>) -> TimerStartRequest` (≤2 params) and `fn at(seconds: i64) -> UnixSeconds`:
- `start` creates Running, events = `[Started @ started_at]`, `stopped_at() == None`.
- `start` with offset (0,5,0) and now=1000 → `started_at == 700`, `created_at == 1000`.
- `start` with empty/whitespace timezone → `EmptyTimezone`.
- `start` with rate `Some(-1.0)` → `InvalidHourlyRate`.
- `start` with name `Some("   ")` → `name() == None`; `display_name()` equals `format_iso_utc(created_at)`.
- Full lifecycle: start → pause(2000) → resume(2500) → pause(3000) → stop(3600): states Running→Paused→Running→Paused→Stopped; events kinds `[Started, Paused, Resumed, Paused, Stopped]`; `stopped_at == Some(3600)`.
- Forbidden: `resume` on Running → `InvalidTransition{Running, Resume}`; `pause` on Paused → `InvalidTransition{Paused, Pause}`; any action on Stopped → `InvalidTransition{Stopped, ...}`; state unchanged after rejection.
- `pause(at)` with `at` before last event → `EventOutOfOrder`.
- `rename` and `set_comment` work in Running, Paused and Stopped.
- Hourly rate stays after stop (`hourly_rate()` unchanged); no setter exists (compile-time guarantee; no test needed).

### 3.12 `src/domain/elapsed.rs`
```rust
pub fn elapsed_seconds(timer: &Timer, now: UnixSeconds) -> Result<i64, DomainError>
fn reference_end(timer: &Timer, now: UnixSeconds) -> UnixSeconds        // stopped_at or now
fn paused_seconds(events: &[TimerEvent], end: UnixSeconds) -> i64       // sum of pause spans
fn pause_span_seconds(events: &[TimerEvent], index: usize, end: UnixSeconds) -> i64
```
Algorithm:
1. `end = timer.stopped_at().unwrap_or(now)`.
2. If `end < timer.started_at()` → `Err(EndBeforeStart { start: timer.started_at(), end })`. Use a `match` on the comparison result, not `if &&`.
3. `paused = paused_seconds(timer.events(), end)`.
4. Return `Ok(end.seconds_since(started_at) - paused)`.
`paused_seconds`: iterate `events.iter().enumerate()`, keep indices where `kind() == EventKind::Paused`, sum `pause_span_seconds`.
`pause_span_seconds(events, index, end)`: `pause_at = events[index].at()`; `span_end = events.get(index + 1).map(|event| event.at()).unwrap_or(end)`; return `span_end.seconds_since(pause_at)`.
Why this works: a Paused event is always followed by Resumed or Stopped (state machine). If the timer is still paused, the open span runs to `end = now`, but for a Paused timer `now` must be frozen: **Rule**: when `timer.state() == Paused`, the reference `end` must be the last Paused event's timestamp, NOT `now`. Therefore step 1 becomes:
1. `end = match (timer.stopped_at(), timer.state()) { (Some(stopped), _) => stopped, (None, TimerState::Paused) => last_pause_at, (None, _) => now }` where `last_pause_at` is the `at()` of the last event (the Paused event is the last event while paused). Write as helper `fn reference_end(timer: &Timer, now: UnixSeconds) -> UnixSeconds` with the 3-arm match. Then open-span contribution is 0 and elapsed is frozen at pause time.
Hence: paused state → elapsed = pause_at - started_at - completed spans. Running → now - started_at - completed spans.

Tests in `elapsed.rs` (use `Timer::start` + transitions):
- Running, start=1000, now=1600 → 600.
- Start 1000, pause 1200, now 1500 (paused) → 200 (frozen); now 9999 → still 200.
- Start 1000, pause 1200, resume 1400, stop 1700 → 500 (200 + 300).
- Multiple cycles: start 0; pause 100; resume 150; pause 300; resume 350; stop 400 → total span 400; paused spans (100→150)=50 and (300→350)=50 → elapsed = 400 - 100 = 300. Expect 300.
- Backdated: start with offset (0,10,0), now=1000 → started_at=400; stop at 1000 → elapsed 600 (= 10 min), matches offset plus real time.
- Stopped timer ignores `now`: stop at 500; `elapsed_seconds(&t, 99999)` equals `elapsed_seconds(&t, 1)` relative to start.
- `now < started_at` on running timer → `EndBeforeStart`.

---

## 4. Rules Compliance Checklist (implementer must verify in 4.2)

- Every struct field is private except the two DTOs `OffsetSegments` and `TimerStartRequest` (justified in 3.9/3.10).
- No method has more than 2 parameters (`Timer::start` 2; `elapsed_seconds` 2; `TimerEvent::new` 2; `format_iso_utc` 1).
- Every method body ≤ 50 lines. Every file ≤ 200 lines (count all lines).
- Nesting depth ≤ 2 in every function. Prefer `match`/`map`/`ok_or` over nested `if`.
- No `if` or `while` condition with more than one boolean section (`&&`/`||`). Extract to a named function (e.g. `is_valid_amount`).
- No literal `60`, `3600`, `86400`, `1460` etc. in logic — use named `const`s (`SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY`, `MINUTES_LIMIT`, `SECONDS_LIMIT`). Algorithm constants in `iso_date_time.rs` may be named consts.
- No comments of commented-out code. Minimal doc comments only where a rule is non-obvious (e.g. UTC choice in `iso_date_time.rs`, pause freeze in `elapsed.rs`).
- Self-documenting names (`started_at`, `stopped_at`, `paused_seconds`, `reference_end`).
- No `unwrap()`, `expect()`, `panic!`, `unreachable!` in non-test code. Test code may `unwrap()`.
- No `egui`, no `rusqlite`, no `std::time::SystemTime` in `src/domain/`.
- No new crate in `Cargo.toml`. `Cargo.lock` unchanged.
- Explicit variable names (no `t`, `e`, `v` outside closures; closures may use `event`).

---

## 5. Step-by-Step Implementation Order (for implementer step 4.2)

1. Create `src/lib.rs` (3.1).
2. Create `src/domain/unix_seconds.rs` (3.3) with its tests.
3. Create `src/domain/iso_date_time.rs` (3.4) with tests.
4. Create `src/domain/timer_state.rs` (3.5) with tests.
5. Create `src/domain/timer_event.rs` (3.6).
6. Create `src/domain/domain_error.rs` (3.7) — needs `OffsetSegment` from step 8: create step 8 first if the compiler complains; order inside this plan is not a dependency rule. Final rule: create `initial_offset.rs` before `domain_error.rs`.
   Revised order: 5 timer_event → 6 hourly_rate (3.8) → 7 initial_offset (3.9) → 8 domain_error (3.7) → 9 timer_start_request (3.10). (Steps 5–9 are the authoritative order; the numbering in the bullet above is the same sequence.)
9. Create `src/domain/timer.rs` (3.11) with tests.
10. Create `src/domain/elapsed.rs` (3.12) with tests.
11. Create `src/domain/mod.rs` (3.2) LAST, with all declarations and re-exports (includes `OffsetSegment`).
12. Run the container check (section 6). Fix until `ALL CHECKS PASSED`.
13. Do NOT commit in step 4.2 (see section 7).

---

## 6. Verification (implementer step 4.2 and 4.6)

Command (run via the `alpine-vm` MCP after `vm_status`; the MCP `vm_run_command` allowlist prefix is `docker`):
```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```
- Authoritative evidence: exit code 0 and the line `ALL CHECKS PASSED`.
- Checks inside the script: `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`.
- If `cargo fmt --check` fails: the implementer fixes the reported formatting by hand in the file (4-space indent, trailing commas, default 100-column width) and re-runs the container check. Do not run `cargo fmt` outside the container.
- Logs land under `logs/checks/` in the project (gitignored per Wave 0; verify with `.gitignore` before any commit — see section 7).
- Expected new tests: unix_seconds 0, iso_date_time 4, timer_state 8, hourly_rate 4, initial_offset 5, domain_error 2, timer 9, elapsed 6. Total ≈ 38. Test count is informative, not a gate; a failing test is a gate.

---

## 7. Git Handling

- Branch: `feat/wave1-domain-model-persistence` (created by orchestrator in global step 2 — implementer does NOT create, switch, merge, or push branches).
- Step 4.2 (implementer): no commit. Only file creation and the container check.
- Step 4.3 (reviewer+simplifier): may request fixes; implementer applies them in 4.3 with no commit.
- Step 4.4 (docs): no commit by this plan's steps.
- Step 4.6 (implementer): after `ALL CHECKS PASSED`:
  1. Run `git status` and read `.gitignore`. Confirm only the 12 files from section 2 are untracked/new (plus the TODO status change if applicable). No `logs/`, no `target/` staged.
  2. `git add src/lib.rs src/domain/` (directory add of the new folder only; nothing else).
  3. `git diff --cached --stat` and verify file list.
  4. Commit with message: `feat(domain): add timer state machine, elapsed computation and typed errors`
  - Single commit for Task 1. Message style matches repo history (`type(scope): summary`).
  5. Do NOT push. Do NOT merge. Do NOT use `--amend` or `--no-verify`.
- Branch, merge and push are handled by the ORCHESTRATOR (global step 5), never by these implementer steps. Remote rule: push only to `origin` (not used here).

---

## 8. Code Review Expectations (step 4.3)

Reviewer/simplifier must check:
- Each rule in section 4 (line counts, depth, args, private fields, no literal magic numbers, single-section conditions).
- Transition table in `timer_state.rs` is the only place with transition logic (grep for `TimerState::` matches outside `timer_state.rs` must only be state reads/assignments).
- `elapsed.rs` never uses system time; `Timer` never reads the clock.
- Errors: every failure returns `DomainError`; no panic paths.
- Public API matches section 3 exactly; no extra `pub` items beyond listed ones.
- Simplify: remove any helper with a single call site only if it does not reduce a rule violation; keep names explicit.
- Verify timezone is never derived from OS in domain code.

---

## 9. Documentation Touchpoints (step 4.4 / orchestrator)

- Step 4.4 (docs specialist): none required for Task 1 beyond structure notes. Do NOT edit `.agent/project-structure.md` here — Task 5 owns it.
- Task 1 does not change `docs/`, `README.md`, `CHANGELOG.md`, `Cargo.toml`, or `tech.md`.
- Step 4.5b (architector) may propose the `architecture.md` domain map after Task 1 is done.

---

## 10. Acceptance Criteria (mapped to TODO Task 1 bullets)

| TODO bullet | Acceptance criterion | Verified by |
|---|---|---|
| Timer entity with name (optional, default ISO creation), comment, start/stop ISO, timezone, hourly rate (immutable), pause/resume list, state | `Timer` exposes all accessors in 3.11; `display_name()` falls back to `format_iso_utc(created_at)`; no setter for rate or timezone; events list exists | timer.rs tests |
| State machine: running→paused\|stopped; paused→running\|stopped; stopped final; other transitions typed errors, no panics | `TimerState::after_action` has exactly 4 allowed rows; `Timer` returns `InvalidTransition` for all others; no panic/unwrap in non-test code | timer_state.rs + timer.rs tests; grep for `panic!`/`unwrap(` in `src/domain` (non-test) = 0 |
| Created directly in running state; no pre-start state | `TimerState` has only Running/Paused/Stopped; `Timer::start` sets Running | timer.rs test |
| Elapsed from persisted timestamps (start + paused spans), not in-memory counter | No counter field in `Timer`; `elapsed_seconds` derives from `started_at`, `stopped_at`, `events` | elapsed.rs tests |
| Backdating: initial offset HH/MM/SS shifts stored start back | `started_at = created_at - offset`; invalid MM/SS rejected | timer.rs + initial_offset.rs tests |
| Timezone captured per timer at start | `timezone` set from request at `start`; empty rejected | timer.rs test |
| Domain no egui/rusqlite deps | grep `egui\|rusqlite` in `src/domain/` returns nothing; `Cargo.toml` unchanged | grep + git diff |
| No new deps; no chrono | `git diff -- Cargo.toml Cargo.lock` empty | git diff |
| Rules: private members, ≤2 args, ≤50 lines/method, ≤200 lines/file, depth ≤2 | Section 4 checklist all green | reviewer step 4.3 |
| Container harness passes | `ALL CHECKS PASSED`, exit 0 | section 6 |

---

## 11. Explicit Scope Exclusions (do NOT implement in Task 1)

- ISO parsing, HH:MM:SS formatting, `SegmentVisibility` (Task 2).
- SQLite, schema, repositories, timer restore-from-storage constructor (Task 3).
- Domain test expansion beyond the unit tests listed here (Task 4 extends matrix).
- OS timezone reading, system clock reading, UI (Wave 2+).
- `main.rs` changes, `Cargo.toml` changes, version bump (no bump; global decision).
- Any git branch, merge, push, or TODO file rename (orchestrator).
