# Plan: Wave 1 Task 3 — SQLite persistence layer (PART 1: schema and storage errors)

Source: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` → Task 3.
Branch: current working branch (no branch operations). Commit only; no push; no version bump; no `Cargo.toml` / `Cargo.lock` changes.
Target implementer: JUNIOR developer, 50% restriction. Do only what this plan lists.

## 1. Scope of PART 1

In scope:
- Module skeleton `src/persistence/` (mod.rs, schema.rs, storage_error.rs, plus placeholders timer_repository.rs, settings_repository.rs, checkpoint_repository.rs).
- Schema SQL constants, schema application with `PRAGMA user_version` versioning, and foreign-key enabling helper.
- `StorageError` enum with `Display`, `Error`, and a mapping function from `rusqlite::Error`, plus its unit tests.
- Gate run and one commit.

Out of scope (PART 2, appended later): repositories, domain rehydration, schema round-trip tests, repository tests, Task 5 docs.

## 2. Verified library facts (rusqlite 0.37.0, bundled; checked via Context7)

- `Connection::pragma_update(schema_name: Option<&str>, pragma_name: &str, value: V) where V: ToSql` → use `None` for `main`.
- `rusqlite::Error::SqliteFailure(rusqlite::ffi::Error, Option<String>)`; `rusqlite::ErrorCode::ConstraintViolation` exists.
- `rusqlite::Error::QueryReturnedNoRows` is produced by `query_row`; `.optional()` converts it to `None`.
- `Connection::transaction(&mut self)` requires `&mut Connection`.
- `rusqlite::Error::sqlite_error(&self) -> Option<&Error>` exists (not used in PART 1).
- Test-only construction of `SqliteFailure`: `rusqlite::ffi::Error { code: rusqlite::ErrorCode::ConstraintViolation, extended_code: 19 }` (fields are public). If `cargo check` rejects this, STOP and report the compiler error; do not guess an alternative.

## 3. Module layout

Create directory `src/persistence/` with these files:

| File | Content in PART 1 | Eventual content (PART 2) |
|---|---|---|
| `src/persistence/mod.rs` | module declarations and `pub use` re-exports | same, plus repository re-exports |
| `src/persistence/schema.rs` | SQL consts, `enable_foreign_keys`, `apply_schema`, version logic | schema-only; no change expected |
| `src/persistence/storage_error.rs` | `StorageError` enum, Display, Error, `from_rusqlite`, unit tests | same |
| `src/persistence/timer_repository.rs` | one doc line only (placeholder) | timer CRUD + event log |
| `src/persistence/settings_repository.rs` | one doc line only (placeholder) | key/value settings access |
| `src/persistence/checkpoint_repository.rs` | one doc line only (placeholder) | single-row checkpoint access |

Edit `src/lib.rs`: add `pub mod persistence;` (keep existing `pub mod domain;` and `pub mod time;`). Keep `pub` on the module so items are reachable from the lib and no dead-code warnings arise under `clippy -D warnings`.

### 3.1 `src/persistence/mod.rs` (exact content)

```rust
//! SQLite persistence: schema creation, versioning and typed storage errors.

mod checkpoint_repository;
mod schema;
mod settings_repository;
mod storage_error;
mod timer_repository;

pub use schema::{apply_schema, enable_foreign_keys, SCHEMA_VERSION};
pub use storage_error::StorageError;
```

Note: `SCHEMA_VERSION` must be `pub const` in `schema.rs` (see 4.2).

### 3.2 Placeholder files (exact content, one line each)

`src/persistence/timer_repository.rs`:
```rust
//! Timer persistence (filled in PART 2).
```
`src/persistence/settings_repository.rs`:
```rust
//! Settings key/value persistence (filled in PART 2).
```
`src/persistence/checkpoint_repository.rs`:
```rust
//! Single-row checkpoint persistence (filled in PART 2).
```

## 4. Schema

### 4.1 Design decisions (fixed; do not change)

- Timestamps are stored as TEXT in the ISO UTC form `YYYY-MM-DDTHH:MM:SSZ` (exactly 20 characters). Writing/reading uses `crate::time::format_iso_utc` / `crate::time::parse_iso_utc` (PART 2). The `CHECK (length(...) = 20)` constraints enforce the width.
- `initial_offset_seconds` stores the backdating offset as non-negative INTEGER seconds (domain `InitialOffset::total_seconds()`).
- `hourly_rate` is REAL nullable, `>= 0` when present. `currency_symbol` is TEXT nullable (no domain behaviour yet; storage only).
- `timer_events.event_type` values are exactly `started`, `paused`, `resumed`, `stopped` (match `EventKind`).
- `timers.state` values are exactly `running`, `paused`, `stopped` (match `TimerState`).
- Foreign keys: `timer_events.timer_id` → `timers.id` with `ON DELETE CASCADE`; `checkpoint.active_timer_id` → `timers.id` with `ON DELETE SET NULL`. Foreign-key enforcement is per-connection and is switched on by `enable_foreign_keys` (4.3).
- Ordering of events: `sequence_number` starting at 0 per timer; unique index on `(timer_id, sequence_number)`.

### 4.2 Exact SQL (put these in `src/persistence/schema.rs`, each as a named `const` of type `&str`)

Constant names and SQL text — use exactly:

`TIMERS_TABLE_SQL`:
```sql
CREATE TABLE IF NOT EXISTS timers (
    id INTEGER PRIMARY KEY,
    name TEXT,
    comment TEXT,
    state TEXT NOT NULL CHECK (state IN ('running', 'paused', 'stopped')),
    created_at TEXT NOT NULL CHECK (length(created_at) = 20),
    started_at TEXT NOT NULL CHECK (length(started_at) = 20),
    stopped_at TEXT CHECK (stopped_at IS NULL OR length(stopped_at) = 20),
    timezone TEXT NOT NULL CHECK (length(trim(timezone)) > 0),
    initial_offset_seconds INTEGER NOT NULL DEFAULT 0 CHECK (initial_offset_seconds >= 0),
    hourly_rate REAL CHECK (hourly_rate IS NULL OR hourly_rate >= 0),
    currency_symbol TEXT,
    CHECK ((state = 'stopped') = (stopped_at IS NOT NULL))
)
```

`TIMER_EVENTS_TABLE_SQL`:
```sql
CREATE TABLE IF NOT EXISTS timer_events (
    id INTEGER PRIMARY KEY,
    timer_id INTEGER NOT NULL REFERENCES timers (id) ON DELETE CASCADE,
    sequence_number INTEGER NOT NULL CHECK (sequence_number >= 0),
    event_type TEXT NOT NULL CHECK (event_type IN ('started', 'paused', 'resumed', 'stopped')),
    occurred_at TEXT NOT NULL CHECK (length(occurred_at) = 20)
)
```

`TIMER_EVENTS_INDEX_SQL`:
```sql
CREATE UNIQUE INDEX IF NOT EXISTS idx_timer_events_timer_sequence ON timer_events (timer_id, sequence_number)
```

`SETTINGS_TABLE_SQL`:
```sql
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY CHECK (length(trim(key)) > 0),
    value TEXT NOT NULL
)
```

`CHECKPOINT_TABLE_SQL`:
```sql
CREATE TABLE IF NOT EXISTS checkpoint (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    active_timer_id INTEGER REFERENCES timers (id) ON DELETE SET NULL,
    snapshot_state TEXT NOT NULL CHECK (snapshot_state IN ('running', 'paused', 'stopped')),
    saved_at TEXT NOT NULL CHECK (length(saved_at) = 20)
)
```

Ordered array (execution order matters: `timers` before `timer_events` and `checkpoint`):
```rust
const SCHEMA_V1_STATEMENTS: [&str; 5] = [
    TIMERS_TABLE_SQL,
    TIMER_EVENTS_TABLE_SQL,
    TIMER_EVENTS_INDEX_SQL,
    SETTINGS_TABLE_SQL,
    CHECKPOINT_TABLE_SQL,
];
```

Note: The SQL strings in Rust must be written as normal string literals (multi-line raw strings `r"..."` are acceptable). Do not store SQL in any other file.

### 4.3 Schema version and functions (`schema.rs`)

Constants:
- `pub const SCHEMA_VERSION: i64 = 1;`

Functions (each ≤ 2 params, body ≤ 50 lines, depth ≤ 2):

1. `pub fn enable_foreign_keys(connection: &Connection) -> Result<(), StorageError>`
   - Body: `connection.execute_batch("PRAGMA foreign_keys = ON;").map_err(StorageError::from_rusqlite)`.
   - Must be called on every connection before any write (PART 2 open function). It is a no-op inside a transaction, so never call it inside `apply_schema`.

2. `pub fn apply_schema(connection: &mut Connection) -> Result<(), StorageError>`
   - Step A: `let found_version = read_user_version(connection)?;`
   - Step B: `match found_version` with arms:
     - `0` → `create_schema_v1(connection)`
     - `SCHEMA_VERSION` → `Ok(())`
     - any other value → `Err(StorageError::UnsupportedSchemaVersion { found: found_version, expected: SCHEMA_VERSION })`
   - Use `match`, not chained `if`, for the three branches.

3. `fn read_user_version(connection: &Connection) -> Result<i64, StorageError>`
   - `connection.pragma_query_value(None, "user_version", |row| row.get(0)).map_err(StorageError::from_rusqlite)`

4. `fn create_schema_v1(connection: &mut Connection) -> Result<(), StorageError>`
   - `let transaction = connection.transaction().map_err(StorageError::from_rusqlite)?;`
   - `execute_schema_statements(&transaction)?;`
   - `transaction.pragma_update(None, "user_version", SCHEMA_VERSION).map_err(StorageError::from_rusqlite)?;`
   - `transaction.commit().map_err(StorageError::from_rusqlite)`

5. `fn execute_schema_statements(transaction: &Transaction) -> Result<(), StorageError>`
   - `for statement in SCHEMA_V1_STATEMENTS { transaction.execute_batch(statement).map_err(StorageError::from_rusqlite)?; }`
   - Keep the loop at depth 1 (the function body is the only block).

Ownership note: `Transaction` is dereferenced to `Connection` for `execute_batch`; pass `&transaction` as shown.

## 5. `StorageError` (`src/persistence/storage_error.rs`)

### 5.1 Enum (exact shape; derive only `Debug`)

Do NOT derive `Clone`, `PartialEq`, or `Eq` (`rusqlite::Error` is not guaranteed to implement them). Tests use `matches!`.

```rust
#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    ConstraintViolation { message: String },
    MissingRow { entity: &'static str },
    MalformedStoredValue { column: &'static str, value: String },
    UnsupportedSchemaVersion { found: i64, expected: i64 },
}
```

Meaning of each variant:
- `Sqlite`: any rusqlite error not classified below. Keeps the source error.
- `ConstraintViolation`: `SqliteFailure` whose code is `ErrorCode::ConstraintViolation`. `message` is the SQLite message or the fallback const `DEFAULT_CONSTRAINT_MESSAGE` (see 5.3).
- `MissingRow`: a row expected by the caller was absent. NOT produced by `from_rusqlite`; PART 2 repositories create it via `.optional()` + `ok_or(StorageError::MissingRow { entity: "timer" })`.
- `MalformedStoredValue`: stored data could not be rehydrated (e.g., bad ISO text, unknown state string). PART 2 creates it.
- `UnsupportedSchemaVersion`: `user_version` is neither 0 nor `SCHEMA_VERSION`.

Rationale for `MissingRow`/`MalformedStoredValue` being built outside the mapping function: `from_rusqlite` has no table/column context.

### 5.2 Mapping function (decision: associated function, NO `From` impl)

```rust
impl StorageError {
    pub fn from_rusqlite(error: rusqlite::Error) -> StorageError { ... }
}
```

Behaviour (implement with a `match` on `error`, delegating to helpers so each body stays short):
- If `error` is `rusqlite::Error::SqliteFailure(ffi_error, message)` AND `ffi_error.code == rusqlite::ErrorCode::ConstraintViolation` → `StorageError::ConstraintViolation { message: message.unwrap_or_else(|| DEFAULT_CONSTRAINT_MESSAGE.to_string()) }`.
- Otherwise → `StorageError::Sqlite(error)`.

Single-section condition rule: the constraint check must be a helper, e.g. `fn is_constraint_violation(error: &rusqlite::Error) -> bool` returning `matches!(error, rusqlite::Error::SqliteFailure(ffi_error, _) if ffi_error.code == rusqlite::ErrorCode::ConstraintViolation)`. Then the mapping `match`/`if` uses only that single call. Do not use `&&` in the mapping function.

Note: `QueryReturnedNoRows` is mapped to `Sqlite(...)` by `from_rusqlite`. That is intentional (see 5.1).

### 5.3 Constants

- `const DEFAULT_CONSTRAINT_MESSAGE: &str = "constraint violated";`

### 5.4 Display and Error

`impl Display for StorageError` (use `std::fmt::{Display, Formatter}`), exact messages:
- `Sqlite(error)` → `write!(formatter, "sqlite error: {error}")`
- `ConstraintViolation { message }` → `write!(formatter, "constraint violation: {message}")`
- `MissingRow { entity }` → `write!(formatter, "missing {entity} row")`
- `MalformedStoredValue { column, value }` → `write!(formatter, "malformed stored value in column {column}: {value}")`
- `UnsupportedSchemaVersion { found, expected }` → `write!(formatter, "unsupported schema version {found}; expected {expected}")`

`impl std::error::Error for StorageError` with:
```rust
fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
        StorageError::Sqlite(error) => Some(error),
        _ => None,
    }
}
```
(Use `use std::error::Error;` and `use std::fmt::{Display, Formatter};` at top — same style as `domain_error.rs`.)

### 5.5 Unit tests (inside `storage_error.rs`, `#[cfg(test)] mod tests { use super::*; ... }`)

Required tests (names exact; each body ≤ 10 lines):
1. `malformed_value_message_names_column_and_value` — build `MalformedStoredValue { column: "state", value: "bogus".to_string() }`; assert `to_string()` contains `"state"` and `"bogus"`.
2. `missing_row_message_names_entity` — `MissingRow { entity: "timer" }`; assert contains `"timer"`.
3. `unsupported_version_message_names_both_versions` — `UnsupportedSchemaVersion { found: 7, expected: 1 }`; assert contains `"7"` and `"1"`.
4. `constraint_failure_maps_to_constraint_violation` — `let error = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error { code: rusqlite::ErrorCode::ConstraintViolation, extended_code: 19 }, Some("UNIQUE constraint failed".to_string()));` then `assert!(matches!(StorageError::from_rusqlite(error), StorageError::ConstraintViolation { message } if message == "UNIQUE constraint failed"));`
5. `constraint_failure_without_message_uses_default` — same with `None`; assert message equals `DEFAULT_CONSTRAINT_MESSAGE`.
6. `no_rows_error_maps_to_sqlite_variant` — `from_rusqlite(rusqlite::Error::QueryReturnedNoRows)` matches `StorageError::Sqlite(_)`.
7. `sqlite_variant_exposes_source` — `StorageError::Sqlite(rusqlite::Error::QueryReturnedNoRows)`; `std::error::Error::source(&error).is_some()`.
8. `malformed_variant_has_no_source` — `source()` is `None`.

Test code rules: no `unwrap()`/`expect()` in tests either? Allowed in tests only if the crate already uses it. The existing tests use `.unwrap()` (see `hourly_rate.rs`), so `unwrap()` in tests is accepted. Production code must not use `unwrap`, `expect`, `panic!`, or indexing that can panic.

### 5.6 Imports for `storage_error.rs`

```rust
use std::error::Error;
use std::fmt::{Display, Formatter};
```

`rusqlite` is referenced by full path (`rusqlite::Error`, `rusqlite::ErrorCode`); do not add a `use rusqlite::...` line unless the file is cleaner with it.

## 6. Style constraints (apply to every file created in PART 1)

- File size ≤ 200 lines including tests (`max-lines-per-file`); target < 125 non-blank/non-import/non-comment lines. `storage_error.rs` is expected ~170 lines with tests; if it exceeds 200, move the tests into `storage_error_tests.rs`, declared via `#[cfg(test)] #[path = "..."]`— STOP and report instead; do not invent a new pattern.
- Method body ≤ 50 lines.
- Functions ≤ 2 parameters.
- Nesting depth ≤ 2 (indentation counted from file/method body).
- Boolean conditions: one section only; extract helpers for compound conditions.
- Members private by default. All helper `fn`s are private (no `pub`) unless listed as `pub` in this plan.
- SQL lives only in named `const`s in `schema.rs`.
- No `unwrap`, `expect`, `panic!`, `unreachable!` in production code.
- No commented-out code. Self-documenting names. Max 1 doc line per placeholder file.
- rustfmt style: 4-space indent, trailing commas in multi-line lists, lines ≤ 100 chars.
- Newlines: real line breaks only in file content.

## 7. Implementer steps (PART 1)

Step 1 — Read context (no edits):
- Read `src/domain/domain_error.rs` (Display/Error style reference) and `src/time/time_error.rs`.
- Read `.gitignore` (already confirmed: `logs/`, `target/`, `*.log` are ignored).

Step 2 — Create files:
- Create `src/persistence/mod.rs` exactly as in 3.1.
- Create the three placeholder files exactly as in 3.2.
- Create `src/persistence/schema.rs` per sections 4.2 and 4.3.
- Create `src/persistence/storage_error.rs` per sections 5.1 to 5.6.

Step 3 — Edit `src/lib.rs`:
- Current content is:
  ```
  //! Library target so the domain is `pub` while `main.rs` does not use it yet:
  //! unused items in a binary-only crate would fail the dead-code gate.
  pub mod domain;
  pub mod time;
  ```
- Add the line `pub mod persistence;` after `pub mod domain;` and before `pub mod time;` (alphabetical). Do not change the doc comment.

Step 4 — Self-check (no tooling yet):
- Grep the new files for `unwrap(`, `expect(`, `panic!`, `todo!` in non-test code; must be none.
- Confirm each file ≤ 200 lines.
- Confirm no `Cargo.toml` / `Cargo.lock` change: `git status` shows none.

Step 5 — Container gate (authoritative):
1. Call `alpine-vm_vm_status`. Must report running and SSH reachable. If not, STOP and report.
2. Call `alpine-vm_vm_run_command` with:
   - `command`: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   - `timeoutMs`: `900000`
3. Success criterion: `exitCode` is `0` AND the output contains `ALL CHECKS PASSED`.
4. If captured output omits cargo stderr (known MCP caveat), read the newest log with `alpine-vm_vm_run_command` `ls /multi-time-counter/logs/checks` then `cat /multi-time-counter/logs/checks/<newest>.log`. Confirm `PASS fmt-check`, `PASS check`, `PASS test`, `PASS clippy` lines.
5. If `FAIL fmt-check`: run `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt` (formats src only), then repeat step 2. Do not edit formatting by hand beyond this.
6. If any other check fails: STOP. Report the failing check name and log path. Do not "fix" by weakening lints, adding `#[allow]`, or removing tests.
7. Compile error caveat: if `ffi::Error` struct-literal construction in test 4/5 fails, STOP and report the exact error (see section 2).

Step 6 — Commit (host Windows git via `bash`; one command per call, no chaining):
1. `git status` — review changes. Expected: modified `src/lib.rs`; untracked `src/persistence/` (7 files) and `.kilo/plans/20261209-wave1-task3-persistence.md` is NOT committed in this commit (plan files are managed by the planner; do not stage them).
2. `git add src/lib.rs src/persistence/mod.rs src/persistence/schema.rs src/persistence/storage_error.rs src/persistence/timer_repository.rs src/persistence/settings_repository.rs src/persistence/checkpoint_repository.rs`
3. `git diff --cached --name-only` — must list exactly those 7 paths. If anything else appears (logs, target, plan file, Cargo files), run `git restore --staged <path>` for it and re-check.
4. `git commit -m "feat(persistence): add schema and storage errors"`
5. `git log --oneline -1` — confirm the commit message.
- Forbidden: `git push`, `git checkout -b`, `git switch`, `git merge`, `git tag`, `git commit --amend`, `--no-verify`, any `git config` change.

Step 7 — Report back to caller: commit hash, gate result (`exitCode 0`, `ALL CHECKS PASSED`), and any deviation. Do not mark TODO Task 3 `[DONE]` (happens after PART 2).

## 8. Acceptance criteria for PART 1

- [ ] `src/persistence/` contains exactly 7 files as listed in 3.
- [ ] `src/lib.rs` declares `pub mod persistence;`.
- [ ] `schema.rs` has the 5 SQL consts and the 5-element `SCHEMA_V1_STATEMENTS` array with exact text from 4.2; `SCHEMA_VERSION == 1`.
- [ ] `apply_schema`, `enable_foreign_keys`, `SCHEMA_VERSION` are re-exported from `persistence/mod.rs`.
- [ ] `StorageError` has exactly the 5 variants in 5.1; `Debug` only derive; `from_rusqlite` is an associated fn, no `From` impl.
- [ ] 8 unit tests in `storage_error.rs` named as in 5.5 and passing.
- [ ] No production `unwrap`/`expect`/`panic!`.
- [ ] Container gate: exit 0 + `ALL CHECKS PASSED`.
- [ ] One commit `feat(persistence): add schema and storage errors` with only the 7 files + `src/lib.rs` staged.
- [ ] No `Cargo.toml`, `Cargo.lock`, `.agent/` or `docs/` changes.

## 9. Known gaps carried to PART 2 (not to be solved in PART 1)

- `Timer` exposes no accessor for the initial offset; PART 2 must derive or add a getter (decision deferred to PART 2 planning).
- `currency_symbol` has no domain counterpart; storage-only in v1 until a later wave.
- `checkpoint` snapshot columns are minimal; Wave 4 may bump `SCHEMA_VERSION` and add a migration step.
- `PRAGMA foreign_keys = ON` must be applied by the PART 2 connection-open function before `apply_schema`.

## PART 2 — Repositories, domain rehydration, tests

Prerequisite: PART 1 is implemented and committed (`feat(persistence): add schema and storage errors`). Every path below is relative to `C:\repo\multi-time-counter`.

### P2.0 Decisions (fixed; the implementer does not revisit them)

| # | Decision |
|---|---|
| D1 | Each repository owns one `rusqlite::Connection` passed by value to `new(connection)`. `new` calls `prepare_connection` (FK pragma, then `apply_schema`). Tests use `Connection::open_in_memory()`. Data-dir path resolution is NOT in this task (Wave 2). |
| D2 | Rehydration lives in the DOMAIN: `Timer::from_record(record: TimerRecord) -> Result<Timer, DomainError>`. Reason: `Timer` fields are private and only `src/domain/timer.rs` may set them. One parameter. |
| D3 | `TimerRecord` is a public DTO struct (pub fields, same exception as `TimerStartRequest`). |
| D4 | Invalid stored data (domain validation failure) is reported as `StorageError::MalformedStoredValue { column: "timer_record", value: <DomainError text> }`. No new `StorageError` variant (PART 1 variant list stays exactly as is). |
| D5 | Domain errors during transitions are NOT storage errors. `TimerRepository::apply_transition` returns a new `TimerUpdateError { Storage(StorageError), Domain(DomainError) }`. |
| D6 | The timer id is a row id (`i64`) owned by persistence. `save` returns it. Loads return `StoredTimer { id, timer }`. The domain `Timer` has no id. |
| D7 | `initial_offset_seconds` is DERIVED on write as `created_at.seconds_since(started_at)`. No new `Timer` getter. On load it is checked against the derived value; mismatch → `MalformedStoredValue { column: "initial_offset_seconds" }`. |
| D8 | `currency_symbol` is always written as SQL `NULL` and never read (storage-only column, no domain counterpart). |
| D9 | Amendment to PART 1 rule "SQL only in schema.rs": DDL stays in `schema.rs`; all DML/query SQL lives as named consts in `src/persistence/statements.rs`. This is the only place DML SQL may appear. |
| D10 | Amendment to PART 1 §6 (no new pattern for tests): tests live in `src/persistence/tests/` (a folder with `mod.rs`), declared in `persistence/mod.rs` as `#[cfg(test)] mod tests;`. Reason: file size limit. |
| D11 | Test-only accessor: `TimerRepository::connection(&self) -> &Connection`, `#[cfg(test)] pub(crate)`. Used by FK tests to run raw SQL. |
| D12 | Transactions: `save` and `apply_transition` each run in exactly one `rusqlite::Transaction`; drop without commit = rollback. Timestamps are caller-provided (`UnixSeconds`); no clock call anywhere in persistence. |
| D13 | Checkpoint is a single row with fixed id `CHECKPOINT_ROW_ID: i64 = 1`, upserted. |
| D14 | Settings: plain upsert, no defaults, no typed values (`String` only). |

### P2.1 Domain changes

#### P2.1.1 `src/domain/domain_error.rs`

- Add variant (unit) to `DomainError`, after `EndBeforeStart`:
  ```rust
  InconsistentTimerRecord,
  ```
- In `impl Display`, add arm (before the closing brace of the match):
  ```rust
  DomainError::InconsistentTimerRecord => {
      write!(formatter, "stored timer record is inconsistent")
  }
  ```
- Add test in the existing `tests` module:
  ```rust
  #[test]
  fn inconsistent_record_message_names_the_record() {
      assert!(DomainError::InconsistentTimerRecord.to_string().contains("record"));
  }
  ```

#### P2.1.2 `src/domain/timer_record.rs` (NEW)

Content, in order:

```rust
use crate::domain::{DomainError, EventKind, TimerAction, TimerEvent, TimerState, UnixSeconds};

#[derive(Debug, Clone, PartialEq)]
pub struct TimerRecord {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub timezone: String,
    pub hourly_rate: Option<f64>,
    pub created_at: UnixSeconds,
    pub started_at: UnixSeconds,
    pub stopped_at: Option<UnixSeconds>,
    pub state: TimerState,
    pub events: Vec<TimerEvent>,
}
```

Functions (all private unless marked `pub(super)`; each ≤ 50 lines):

1. `pub(super) fn validate_record(record: &TimerRecord) -> Result<(), DomainError>`
   Body exactly:
   ```rust
   ensure_timestamps_are_ordered(record)?;
   ensure_stop_time_matches_state(record)?;
   ensure_events_replay_to_state(record)
   ```
2. `fn ensure_timestamps_are_ordered(record: &TimerRecord) -> Result<(), DomainError>`
   ```rust
   match (record.created_at >= record.started_at, events_are_chronological(&record.events)) {
       (true, true) => Ok(()),
       _ => Err(DomainError::InconsistentTimerRecord),
   }
   ```
3. `fn events_are_chronological(events: &[TimerEvent]) -> bool`
   `events.windows(2).all(|pair| match pair { [previous, next] => previous.at() <= next.at(), _ => false })`
4. `fn ensure_stop_time_matches_state(record: &TimerRecord) -> Result<(), DomainError>`
   ```rust
   match (record.state, record.stopped_at, record.events.last()) {
       (TimerState::Stopped, Some(stopped_at), Some(last_event)) if last_event.at() == stopped_at => Ok(()),
       (TimerState::Stopped, _, _) => Err(DomainError::InconsistentTimerRecord),
       (_, None, _) => Ok(()),
       _ => Err(DomainError::InconsistentTimerRecord),
   }
   ```
5. `fn ensure_events_replay_to_state(record: &TimerRecord) -> Result<(), DomainError>`
   ```rust
   ensure_starts_with_start_event(record)?;
   match replayed_state(&record.events) {
       Some(state) if state == record.state => Ok(()),
       _ => Err(DomainError::InconsistentTimerRecord),
   }
   ```
6. `fn ensure_starts_with_start_event(record: &TimerRecord) -> Result<(), DomainError>`
   ```rust
   match record.events.first() {
       Some(first_event) if is_start_event(first_event, record.started_at) => Ok(()),
       _ => Err(DomainError::InconsistentTimerRecord),
   }
   ```
7. `fn is_start_event(event: &TimerEvent, started_at: UnixSeconds) -> bool`
   `event.kind() == EventKind::Started && event.at() == started_at` is a compound condition → write instead:
   `match event.kind() { EventKind::Started => event.at() == started_at, _ => false }`
8. `fn replayed_state(events: &[TimerEvent]) -> Option<TimerState>`
   ```rust
   events.iter().skip(1).try_fold(TimerState::Running, |state, event| {
       state.after_action(action_for_event(event.kind())?)
   })
   ```
9. `fn action_for_event(kind: EventKind) -> Option<TimerAction>`
   `match kind { EventKind::Started => None, EventKind::Paused => Some(TimerAction::Pause), EventKind::Resumed => Some(TimerAction::Resume), EventKind::Stopped => Some(TimerAction::Stop) }`

Tests (`#[cfg(test)] mod tests { use super::*; ... }`), helper:
```rust
fn record_with(state: TimerState, stopped_at: Option<i64>, events: Vec<TimerEvent>) -> TimerRecord
```
Fixed fields: name None, comment None, timezone "UTC", hourly_rate None, created_at 1000, started_at 400, stopped_at mapped from argument. Events helper `event(kind, seconds)` = `TimerEvent::new(kind, UnixSeconds::new(seconds))`.
Tests (exact names):
- `running_record_with_pause_validates`: state Paused, events [Started@400, Paused@700] → `validate_record` Ok.
- `stopped_record_without_stop_time_is_rejected`: state Stopped, stopped_at None, events [Started@400, Stopped@700] → Err(InconsistentTimerRecord).
- `running_record_with_stop_time_is_rejected`: state Running, stopped_at Some(700), events [Started@400] → Err.
- `non_chronological_events_are_rejected`: state Paused, events [Started@400, Paused@700, Resumed@600] → hmm (state Running needed; use state Running, events [Started@400, Paused@700, Resumed@600]) → Err.
- `event_sequence_not_matching_state_is_rejected`: state Running, events [Started@400, Paused@700] → Err.
- `first_event_must_be_started`: state Running, events [Paused@400] → Err.

#### P2.1.3 `src/domain/timer.rs`

- Extend the import at line 1-4 with `TimerRecord` and add `use crate::domain::timer_record::validate_record;`.
- Add, inside `impl Timer` (after `start`):
  ```rust
  pub fn from_record(record: TimerRecord) -> Result<Timer, DomainError> {
      validate_record(&record)?;
      let timezone = normalize_timezone(&record.timezone)?;
      let hourly_rate = record.hourly_rate.map(HourlyRate::new).transpose()?;
      Ok(Timer {
          name: record.name,
          comment: record.comment,
          timezone,
          hourly_rate,
          created_at: record.created_at,
          started_at: record.started_at,
          stopped_at: record.stopped_at,
          state: record.state,
          events: record.events,
      })
  }
  ```
- Expected file size after change: ~170 lines (limit 200). Do not add tests to this file.

#### P2.1.4 `src/domain/mod.rs`

- Add `mod timer_record;` after `mod timer_event;` (keep alphabetical order).
- Add `pub use timer_record::TimerRecord;` after the `timer_start_request` re-export line.

### P2.2 Persistence changes

#### P2.2.1 `src/persistence/schema.rs`

- Add (private to crate, used by repositories):
  ```rust
  pub(super) fn prepare_connection(connection: &mut Connection) -> Result<(), StorageError> {
      enable_foreign_keys(connection)?;
      apply_schema(connection)
  }
  ```
- No other change.

#### P2.2.2 `src/persistence/statements.rs` (NEW)

Named consts, exact SQL text (each `pub(super) const NAME: &str = "...";`):

- `INSERT_TIMER_SQL`:
  `INSERT INTO timers (name, comment, state, created_at, started_at, stopped_at, timezone, initial_offset_seconds, hourly_rate, currency_symbol) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)`
- `INSERT_TIMER_EVENT_SQL`:
  `INSERT INTO timer_events (timer_id, sequence_number, event_type, occurred_at) VALUES (?1, ?2, ?3, ?4)`
- `UPDATE_TIMER_STATE_SQL`:
  `UPDATE timers SET state = ?2, stopped_at = ?3 WHERE id = ?1`
- `SELECT_TIMER_BY_ID_SQL`:
  `SELECT name, comment, state, created_at, started_at, stopped_at, timezone, initial_offset_seconds, hourly_rate FROM timers WHERE id = ?1`
  (column indexes 0..=8 in this order)
- `SELECT_TIMER_IDS_BY_STATE_SQL`:
  `SELECT id FROM timers WHERE state = ?1 ORDER BY id`
- `SELECT_EVENTS_BY_TIMER_SQL`:
  `SELECT event_type, occurred_at FROM timer_events WHERE timer_id = ?1 ORDER BY sequence_number`
- `SELECT_SETTING_VALUE_SQL`:
  `SELECT value FROM settings WHERE key = ?1`
- `UPSERT_SETTING_SQL`:
  `INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value`
- `SELECT_CHECKPOINT_SQL`:
  `SELECT active_timer_id, snapshot_state, saved_at FROM checkpoint WHERE id = ?1`
- `UPSERT_CHECKPOINT_SQL`:
  `INSERT INTO checkpoint (id, active_timer_id, snapshot_state, saved_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT (id) DO UPDATE SET active_timer_id = excluded.active_timer_id, snapshot_state = excluded.snapshot_state, saved_at = excluded.saved_at`
- `DELETE_CHECKPOINT_SQL`:
  `DELETE FROM checkpoint WHERE id = ?1`
- Test-only (annotate each with `#[cfg(test)]`):
  - `COUNT_EVENTS_BY_TIMER_SQL`: `SELECT COUNT(*) FROM timer_events WHERE timer_id = ?1`
  - `DELETE_TIMER_SQL`: `DELETE FROM timers WHERE id = ?1`

No other content in this file. No functions.

#### P2.2.3 `src/persistence/storage_codes.rs` (NEW)

Imports: `use crate::domain::{EventKind, TimerState, UnixSeconds}; use crate::persistence::StorageError;` and `use crate::time::{format_iso_utc, parse_iso_utc};`

Functions (exact signatures):
- `pub(super) fn encode_state(state: TimerState) -> &'static str` → `Running`→`"running"`, `Paused`→`"paused"`, `Stopped`→`"stopped"` (match).
- `pub(super) fn decode_state(text: &str) -> Result<TimerState, StorageError>` → match on the three literals; `_` → `Err(malformed_value("state", text))`.
- `pub(super) fn encode_kind(kind: EventKind) -> &'static str` → `Started`→`"started"`, `Paused`→`"paused"`, `Resumed`→`"resumed"`, `Stopped`→`"stopped"`.
- `pub(super) fn decode_kind(text: &str) -> Result<EventKind, StorageError>` → inverse; `_` → `malformed_value("event_type", text)`.
- `pub(super) fn encode_timestamp(at: UnixSeconds) -> String` → `format_iso_utc(at)`.
- `pub(super) fn decode_timestamp(column: &'static str, text: &str) -> Result<UnixSeconds, StorageError>` → `parse_iso_utc(text).map_err(|_| malformed_value(column, text))`.
- `pub(super) fn decode_optional_timestamp(column: &'static str, text: Option<&str>) -> Result<Option<UnixSeconds>, StorageError>` → `text.map(|value| decode_timestamp(column, value)).transpose()`.
- `fn malformed_value(column: &'static str, text: &str) -> StorageError` → `StorageError::MalformedStoredValue { column, value: text.to_string() }`.

Tests (inside the file):
- `unknown_state_text_is_malformed`: `decode_state("bogus")` matches `Err(StorageError::MalformedStoredValue { column: "state", .. })` via `matches!`.
- `timestamp_round_trips_through_text`: `decode_timestamp("created_at", &encode_timestamp(UnixSeconds::new(951_782_400)))` == `Ok(UnixSeconds::new(951_782_400))`.

#### P2.2.4 `src/persistence/stored_timer.rs` (NEW)

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct StoredTimer { id: i64, timer: Timer }
impl StoredTimer {
    pub(super) fn new(id: i64, timer: Timer) -> Self
    pub fn id(&self) -> i64
    pub fn timer(&self) -> &Timer
    pub(super) fn into_timer(self) -> Timer
}
```
Imports: `use crate::domain::Timer;`

#### P2.2.5 `src/persistence/timer_transition.rs` (NEW)

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerTransition { pub timer_id: i64, pub action: TimerAction, pub at: UnixSeconds }
```
DTO with pub fields (D3 precedent). Imports `TimerAction`, `UnixSeconds` from `crate::domain`. Derive `PartialEq` only if `TimerAction` has it (it does).

#### P2.2.6 `src/persistence/event_insert.rs` (NEW)

```rust
#[derive(Debug, Clone, Copy)]
pub(super) struct EventInsert { pub timer_id: i64, pub sequence_number: i64, pub event: TimerEvent }
```
Imports `TimerEvent` from `crate::domain`.

#### P2.2.7 `src/persistence/timer_update_error.rs` (NEW)

```rust
#[derive(Debug)]
pub enum TimerUpdateError { Storage(StorageError), Domain(DomainError) }
```
- `impl From<StorageError> for TimerUpdateError` → `Storage(error)`.
- `impl From<DomainError> for TimerUpdateError` → `Domain(error)`.
- `impl Display`: `Storage(e)` → `write!(f, "storage failure: {e}")`; `Domain(e)` → `write!(f, "domain rejected update: {e}")`.
- `impl std::error::Error`: `source` → `Some(error)` for both arms (`Storage(error) => Some(error)`, `Domain(error) => Some(error)`).
- Test `domain_rejection_message_names_domain_error`: `TimerUpdateError::Domain(DomainError::EmptyTimezone).to_string().contains("timezone")` is true.

#### P2.2.8 `src/persistence/checkpoint_snapshot.rs` (NEW)

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckpointSnapshot { pub active_timer_id: Option<i64>, pub snapshot_state: TimerState, pub saved_at: UnixSeconds }
```
DTO, pub fields.

#### P2.2.9 `src/persistence/timer_reader.rs` (NEW)

Imports: `rusqlite::{params, Connection, OptionalExtension, Row}`, domain types, `crate::persistence::{...}` as needed via `super::`.

Private struct (DTO for one timers row, columns in SELECT order):
```rust
struct TimerRow {
    name: Option<String>,
    comment: Option<String>,
    state: String,
    created_at: String,
    started_at: String,
    stopped_at: Option<String>,
    timezone: String,
    initial_offset_seconds: i64,
    hourly_rate: Option<f64>,
}
struct EventRow { event_type: String, occurred_at: String }
```

Functions:
1. `pub(super) fn load_stored_timer(connection: &Connection, timer_id: i64) -> Result<Option<StoredTimer>, StorageError>`
   - `match read_timer_row(connection, timer_id)? { None => Ok(None), Some(row) => { let timer = build_timer(connection, timer_id, row)?; Ok(Some(StoredTimer::new(timer_id, timer))) } }`
2. `pub(super) fn load_timer_ids_by_state(connection: &Connection, state: TimerState) -> Result<Vec<i64>, StorageError>`
   - `let mut statement = connection.prepare(SELECT_TIMER_IDS_BY_STATE_SQL).map_err(StorageError::from_rusqlite)?;`
   - `let rows = statement.query_map(params![encode_state(state)], |row| row.get::<_, i64>(0)).map_err(StorageError::from_rusqlite)?;`
   - `rows.collect::<Result<Vec<i64>, rusqlite::Error>>().map_err(StorageError::from_rusqlite)`
   - Borrow rule: `rows` is a local declared after `statement`; never write `statement.query_map(...).collect()` as the tail expression (temporary borrow of `statement` outlives it → E0597).
3. `fn read_timer_row(connection: &Connection, timer_id: i64) -> Result<Option<TimerRow>, StorageError>`
   - `connection.query_row(SELECT_TIMER_BY_ID_SQL, params![timer_id], map_timer_row).optional().map_err(StorageError::from_rusqlite)`
4. `fn map_timer_row(row: &Row<'_>) -> rusqlite::Result<TimerRow>` → `row.get(0)`…`row.get(8)` in field order.
5. `fn build_timer(connection: &Connection, timer_id: i64, row: TimerRow) -> Result<Timer, StorageError>`
   ```rust
   let event_rows = read_event_rows(connection, timer_id)?;
   let events = decode_events(&event_rows)?;
   let record = record_from_row(row, events)?;
   ensure_offset_matches(&record, stored_offset)  // see 7
   Timer::from_record(record).map_err(malformed_timer_record)
   ```
   (Keep `stored_offset = row.initial_offset_seconds` captured before moving `row` into `record_from_row`. Order: capture offset, build record, check offset, then `Timer::from_record`.)
6. `fn read_event_rows(connection: &Connection, timer_id: i64) -> Result<Vec<EventRow>, StorageError>`: same pattern as #2 with `SELECT_EVENTS_BY_TIMER_SQL`; row mapper `|row| Ok(EventRow { event_type: row.get(0)?, occurred_at: row.get(1)? })`.
7. `fn decode_events(event_rows: &[EventRow]) -> Result<Vec<TimerEvent>, StorageError>` → `event_rows.iter().map(decode_event).collect()`.
8. `fn decode_event(row: &EventRow) -> Result<TimerEvent, StorageError>` → `let kind = decode_kind(&row.event_type)?; let at = decode_timestamp("occurred_at", &row.occurred_at)?; Ok(TimerEvent::new(kind, at))`.
9. `fn record_from_row(row: TimerRow, events: Vec<TimerEvent>) -> Result<TimerRecord, StorageError>`
   ```rust
   Ok(TimerRecord {
       name: row.name,
       comment: row.comment,
       timezone: row.timezone,
       hourly_rate: row.hourly_rate,
       created_at: decode_timestamp("created_at", &row.created_at)?,
       started_at: decode_timestamp("started_at", &row.started_at)?,
       stopped_at: decode_optional_timestamp("stopped_at", row.stopped_at.as_deref())?,
       state: decode_state(&row.state)?,
       events,
   })
   ```
   Note: `row.stopped_at.as_deref()` borrows `row` while other fields are moved. Compile-order caveat: move `row.name` etc. only after the borrowing expressions are evaluated; to avoid the partial-move error, bind `let stopped_at = decode_optional_timestamp(...)?;` and the other decoded values into locals first, then build the struct. Mandatory.
10. `fn ensure_offset_matches(record: &TimerRecord, stored_offset: i64) -> Result<(), StorageError>`
    ```rust
    match record.created_at.seconds_since(record.started_at) == stored_offset {
        true => Ok(()),
        false => Err(StorageError::MalformedStoredValue { column: "initial_offset_seconds", value: stored_offset.to_string() }),
    }
    ```
    (Single boolean section; ok.)
11. `fn malformed_timer_record(error: DomainError) -> StorageError` → `StorageError::MalformedStoredValue { column: "timer_record", value: error.to_string() }`.

Note: `build_timer` must have ≤ 50 body lines; it will be ~10.

#### P2.2.10 `src/persistence/timer_repository.rs` (NEW)

Imports: `rusqlite::{params, Connection, Transaction}`; `crate::domain::{DomainError, HourlyRate, Timer, TimerState}`; `super::schema::prepare_connection`, `super::statements::{...}`, `super::storage_codes::{encode_kind, encode_state, encode_timestamp}`, `super::timer_reader`, etc.

```rust
pub struct TimerRepository { connection: Connection }
```

Methods (in `impl TimerRepository`):
1. `pub fn new(mut connection: Connection) -> Result<Self, StorageError>`
   `prepare_connection(&mut connection)?; Ok(Self { connection })`
2. `pub fn save(&mut self, timer: &Timer) -> Result<i64, StorageError>`
   ```rust
   let transaction = self.connection.transaction().map_err(StorageError::from_rusqlite)?;
   let timer_id = insert_timer_row(&transaction, timer)?;
   for (index, event) in timer.events().iter().enumerate() {
       insert_event(&transaction, EventInsert { timer_id, sequence_number: index as i64, event: *event })?;
   }
   transaction.commit().map_err(StorageError::from_rusqlite)?;
   Ok(timer_id)
   ```
3. `pub fn load_by_id(&self, timer_id: i64) -> Result<Option<StoredTimer>, StorageError>` → `timer_reader::load_stored_timer(&self.connection, timer_id)`.
4. `pub fn list_by_state(&self, state: TimerState) -> Result<Vec<StoredTimer>, StorageError>`
   ```rust
   let timer_ids = timer_reader::load_timer_ids_by_state(&self.connection, state)?;
   timer_ids.into_iter().map(|timer_id| load_existing(&self.connection, timer_id)).collect()
   ```
   with private `fn load_existing(connection: &Connection, timer_id: i64) -> Result<StoredTimer, StorageError>` → `timer_reader::load_stored_timer(connection, timer_id)?.ok_or(StorageError::MissingRow { entity: "timer" })`.
5. `pub fn apply_transition(&mut self, transition: TimerTransition) -> Result<(), TimerUpdateError>`
   ```rust
   let transaction = self.connection.transaction().map_err(StorageError::from_rusqlite)?;
   let mut timer = load_timer_for_update(&transaction, transition.timer_id)?;
   let previous_event_count = timer.events().len();
   dispatch_action(&mut timer, transition)?;
   let latest_event = timer.events().last().copied().ok_or(StorageError::MissingRow { entity: "timer event" })?;
   insert_event(&transaction, EventInsert { timer_id: transition.timer_id, sequence_number: previous_event_count as i64, event: latest_event })?;
   transaction.execute(UPDATE_TIMER_STATE_SQL, params![transition.timer_id, encode_state(timer.state()), timer.stopped_at().map(encode_timestamp)]).map_err(StorageError::from_rusqlite)?;
   transaction.commit().map_err(StorageError::from_rusqlite)?;
   Ok(())
   ```
   `?` on `StorageError` and `DomainError` converts via the From impls in TimerUpdateError. Dropping `transaction` on early return = rollback.
   Note: `timer.events().last().copied()` requires `TimerEvent: Copy` (it is).
   Body ≈ 14 lines.
6. `#[cfg(test)] pub(crate) fn connection(&self) -> &Connection { &self.connection }`

Private free functions:
- `fn insert_timer_row(transaction: &Transaction<'_>, timer: &Timer) -> Result<i64, StorageError>`:
  ```rust
  let initial_offset_seconds = timer.created_at().seconds_since(timer.started_at());
  transaction.execute(INSERT_TIMER_SQL, params![
      timer.name(),
      timer.comment(),
      encode_state(timer.state()),
      encode_timestamp(timer.created_at()),
      encode_timestamp(timer.started_at()),
      timer.stopped_at().map(encode_timestamp),
      timer.timezone(),
      initial_offset_seconds,
      timer.hourly_rate().map(HourlyRate::amount),
  ]).map_err(StorageError::from_rusqlite)?;
  Ok(transaction.last_insert_rowid())
  ```
  (`HourlyRate::amount` takes `self`, `HourlyRate: Copy` → fn path works.)
- `fn insert_event(transaction: &Transaction<'_>, insert: EventInsert) -> Result<(), StorageError>`:
  `transaction.execute(INSERT_TIMER_EVENT_SQL, params![insert.timer_id, insert.sequence_number, encode_kind(insert.event.kind()), encode_timestamp(insert.event.at())]).map(|_| ()).map_err(StorageError::from_rusqlite)`
- `fn load_timer_for_update(transaction: &Transaction<'_>, timer_id: i64) -> Result<Timer, StorageError>` → `load_existing(transaction, timer_id).map(StoredTimer::into_timer)` (pass `transaction` where `&Connection` expected: deref coercion; if the compiler rejects it, write `&**transaction`... no: write `transaction.deref()` is not allowed; use `let connection: &Connection = transaction;` — the implementer uses the deref-coercion form and must not change the signature).
- `fn dispatch_action(timer: &mut Timer, transition: TimerTransition) -> Result<(), DomainError>`:
  ```rust
  match transition.action {
      TimerAction::Pause => timer.pause(transition.at),
      TimerAction::Resume => timer.resume(transition.at),
      TimerAction::Stop => timer.stop(transition.at),
  }
  ```
  Import `TimerAction` from crate::domain.

`load_existing` in TimerRepository file: signature `fn load_existing(connection: &Connection, timer_id: i64)`; for the transaction call pass `transaction` (coerces). Make sure `load_existing` is used by both list_by_state and load_timer_for_update.

#### P2.2.11 `src/persistence/settings_repository.rs` (NEW)

```rust
pub struct SettingsRepository { connection: Connection }
impl SettingsRepository {
    pub fn new(mut connection: Connection) -> Result<Self, StorageError> { prepare_connection(&mut connection)?; Ok(Self { connection }) }
    pub fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.connection.query_row(SELECT_SETTING_VALUE_SQL, params![key], |row| row.get::<_, String>(0)).optional().map_err(StorageError::from_rusqlite)
    }
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.connection.execute(UPSERT_SETTING_SQL, params![key, value]).map(|_| ()).map_err(StorageError::from_rusqlite)
    }
}
```
Empty key rejected by table CHECK → `ConstraintViolation`. No trimming, no defaults.

#### P2.2.12 `src/persistence/checkpoint_repository.rs` (NEW)

```rust
const CHECKPOINT_ROW_ID: i64 = 1;
pub struct CheckpointRepository { connection: Connection }
```
- `new` same as settings.
- `pub fn save(&mut self, snapshot: CheckpointSnapshot) -> Result<(), StorageError>` → execute `UPSERT_CHECKPOINT_SQL` with `params![CHECKPOINT_ROW_ID, snapshot.active_timer_id, encode_state(snapshot.snapshot_state), encode_timestamp(snapshot.saved_at)]`.
- `pub fn load(&self) -> Result<Option<CheckpointSnapshot>, StorageError>`:
  ```rust
  let raw = self.connection.query_row(SELECT_CHECKPOINT_SQL, params![CHECKPOINT_ROW_ID], read_checkpoint_columns).optional().map_err(StorageError::from_rusqlite)?;
  raw.map(decode_checkpoint).transpose()
  ```
  - `read_checkpoint_columns(row: &Row<'_>) -> rusqlite::Result<(Option<i64>, String, String)>` → `(row.get(0)?, row.get(1)?, row.get(2)?)`.
  - `fn decode_checkpoint(columns: (Option<i64>, String, String)) -> Result<CheckpointSnapshot, StorageError>` → `Ok(CheckpointSnapshot { active_timer_id: columns.0, snapshot_state: decode_state(&columns.1)?, saved_at: decode_timestamp("saved_at", &columns.2)? })`.
    (Use a named tuple-free form if clippy complains; it will not.)
- `pub fn clear(&mut self) -> Result<(), StorageError>` → execute `DELETE_CHECKPOINT_SQL` with `params![CHECKPOINT_ROW_ID]`.

Note `save` takes 1 param (DTO) — compliant with ≤2 rule.

#### P2.2.13 `src/persistence/mod.rs` (REPLACE full content)

```rust
//! SQLite persistence: schema, typed storage errors and repositories.

mod checkpoint_repository;
mod checkpoint_snapshot;
mod event_insert;
mod schema;
mod settings_repository;
mod statements;
mod storage_codes;
mod storage_error;
mod stored_timer;
mod timer_reader;
mod timer_repository;
mod timer_transition;
mod timer_update_error;
#[cfg(test)]
mod tests;

pub use checkpoint_repository::CheckpointRepository;
pub use checkpoint_snapshot::CheckpointSnapshot;
pub use schema::{apply_schema, enable_foreign_keys, SCHEMA_VERSION};
pub use settings_repository::SettingsRepository;
pub use storage_error::StorageError;
pub use stored_timer::StoredTimer;
pub use timer_repository::TimerRepository;
pub use timer_transition::TimerTransition;
pub use timer_update_error::TimerUpdateError;
```
`schema::prepare_connection` is `pub(super)`; repositories import it via `super::schema::prepare_connection`. Do not re-export.

#### P2.2.14 Placeholder files (PART 1 §3.2) are replaced
- `timer_repository.rs`, `settings_repository.rs`, `checkpoint_repository.rs`: full content per P2.2.10–12 (overwrite the one-line placeholder).

### P2.3 Tests

Folder `src/persistence/tests/` (NEW), files:

#### `mod.rs`
```rust
mod checkpoint_repository_tests;
mod fixtures;
mod settings_repository_tests;
mod timer_round_trip_tests;
mod timer_transition_tests;
```

#### `fixtures.rs`
- `pub(super) fn at(seconds: i64) -> UnixSeconds`
- `pub(super) fn request(name: Option<&str>, rate: Option<f64>, offset_minutes: u32) -> TimerStartRequest` → name mapped to owned String; `timezone: "Europe/Lisbon".to_string()`, `comment: None`, `initial_offset` via `InitialOffset::from_segments(OffsetSegments { hours: 0, minutes: offset_minutes, seconds: 0 }).unwrap()`.
- `pub(super) fn open_repository() -> TimerRepository` → `TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()`.

Tests use `unwrap()`/`assert_eq!` (allowed in tests per PART 1 §5.5). Every test body ≤ 25 lines.

#### `timer_round_trip_tests.rs`
1. `lifecycle_timer_round_trips_every_field`
   - `let mut expected = Timer::start(request(Some(" Invoice work "), Some(25.5), 10), at(1000)).unwrap();` — note: name trimmed by domain to "Invoice work"; comment set via `expected.set_comment(Some("draft".to_string()))` BEFORE save (comment is not in the request). Timezone from fixture is "Europe/Lisbon".
   - Apply in-memory: `expected.pause(at(700))`, `resume(at(800))`, `pause(at(900))`, `resume(at(1000))`, `stop(at(1100))` (each `.unwrap()`).
   - Hmm: the save happens AFTER these in-memory transitions (full timer). Then `let mut repository = open_repository(); let id = repository.save(&expected).unwrap(); let loaded = repository.load_by_id(id).unwrap().unwrap();`
   - Asserts: `assert_eq!(loaded.id(), id); assert_eq!(loaded.timer(), &expected);` then field asserts: `name() == Some("Invoice work")`, `comment() == Some("draft")`, `timezone() == "Europe/Lisbon"`, `hourly_rate() == HourlyRate::new(25.5).ok()`, `created_at() == at(1000)`, `started_at() == at(400)`, `stopped_at() == Some(at(1100))`, `state() == TimerState::Stopped`, `events().len() == 6`, and `events()` equals the expected 6-kind sequence `[Started, Paused, Resumed, Paused, Resumed, Stopped]` (compare `kind()` per event).
   - Must have `Timer::start` with `now = at(1000)` and offset 10 min → started_at 400 (600 s back). Verified against domain test `start_validates_inputs_and_backdates` pattern.
   - `set_comment` is `pub`, OK.
2. `running_timer_without_optional_fields_round_trips`: `Timer::start(request(None, None, 0), at(1000))`; save; load; `assert_eq!(loaded.timer(), &timer)`; `stopped_at() == None`; `hourly_rate() == None`; `name() == None`; `comment() == None`; events len 1.
3. `load_by_id_returns_none_for_unknown_id`: `open_repository().load_by_id(999)` → `Ok(None)`.
4. `save_returns_distinct_ids`: two saves → ids differ.

#### `timer_transition_tests.rs`
1. `repository_transitions_match_in_memory_domain_timer`: Save timer A (`start(request(None,None,0), at(1000))`); then `apply_transition` with Pause@1200, Resume@1300, Stop@1500 (TimerTransition { timer_id: id, action, at }). Build B identically in memory (same start + pause/resume/stop). `load_by_id(id).timer() == &B`. Also events len 4 (Started, Paused, Resumed, Stopped).
2. `invalid_transition_leaves_stored_state_unchanged`: save start@1000, apply Stop@1100 (Ok), apply Pause@1200 → `Err(TimerUpdateError::Domain(DomainError::InvalidTransition { from: TimerState::Stopped, action: TimerAction::Pause }))` (assert via `assert_eq!` — TimerUpdateError does NOT derive PartialEq; use `matches!`). Then `load_by_id(id)` events len still 2 and state Stopped.
3. `out_of_order_transition_is_rejected_without_writing`: start@1000, pause@1200 (Ok), resume@1100 → matches `Domain(DomainError::EventOutOfOrder { .. })`; events len still 2.
4. `transition_on_unknown_timer_is_missing_row`: `apply_transition(TimerTransition { timer_id: 999, action: Pause, at: at(1200) })` → `matches!(…, Err(TimerUpdateError::Storage(StorageError::MissingRow { entity: "timer" })))`.
5. `list_by_state_returns_only_matching_timers`: save A (running), save B, apply Stop to B; `list_by_state(Running)` → ids == [A]; `list_by_state(Stopped)` → ids == [B]; `list_by_state(Paused)` → empty.
6. `event_row_with_unknown_timer_is_rejected_by_foreign_key`: `repository.connection().execute(INSERT_TIMER_EVENT_SQL, params![999_i64, 0_i64, "started", "1970-01-01T00:00:00Z"])` → `Err(rusqlite::Error)`; map with `StorageError::from_rusqlite` and `matches!(…, StorageError::ConstraintViolation { .. })`.
7. `deleting_timer_cascades_to_its_events`: save start + pause (2 events), `connection().execute(DELETE_TIMER_SQL, params![id])`, then `connection().query_row(COUNT_EVENTS_BY_TIMER_SQL, params![id], |row| row.get::<_, i64>(0))` == 0.
   Note: the test module must import `statements::{...}` via `crate::persistence::statements::{...}` (private module is visible to descendants of persistence).

#### `settings_repository_tests.rs`
Helper: `fn open_settings() -> SettingsRepository { SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap() }`
1. `missing_setting_returns_none` → `get("theme") == Ok(None)`.
2. `set_then_get_returns_value` → set("theme","dark"), get == Some("dark").
3. `set_overwrites_existing_value` → set twice, second value returned.
4. `empty_key_is_rejected_as_constraint_violation` → `set("", "x")` matches `Err(StorageError::ConstraintViolation { .. })`.

#### `checkpoint_repository_tests.rs`
Helper `open_checkpoint() -> CheckpointRepository`.
1. `empty_checkpoint_loads_as_none`.
2. `saved_snapshot_round_trips`: snapshot `{ active_timer_id: None, snapshot_state: TimerState::Paused, saved_at: at(1000) }` → save → load == Some(snapshot).
3. `second_save_overwrites_single_row`: save Paused@1000, then Running@2000 → load == Running@2000.
4. `clear_removes_snapshot`: save then clear → load None; clear on empty repo also Ok(()).
5. `unknown_active_timer_is_rejected`: snapshot `active_timer_id: Some(999)` → save matches `Err(StorageError::ConstraintViolation { .. })`.

### P2.4 Implementation order (file by file, tests included)

Each step: create/edit, then `cargo`-free self-check: no `unwrap(`/`expect(`/`panic!` outside `#[cfg(test)]`; file ≤ 200 lines.

1. `src/domain/domain_error.rs` — P2.1.1.
2. `src/domain/timer_record.rs` — P2.1.2 (incl. its tests).
3. `src/domain/timer.rs` — P2.1.3.
4. `src/domain/mod.rs` — P2.1.4.
5. `src/persistence/schema.rs` — P2.2.1.
6. `src/persistence/statements.rs` — P2.2.2.
7. `src/persistence/storage_codes.rs` — P2.2.3 (incl. tests).
8. `src/persistence/stored_timer.rs` — P2.2.4.
9. `src/persistence/timer_transition.rs` — P2.2.5.
10. `src/persistence/event_insert.rs` — P2.2.6.
11. `src/persistence/timer_update_error.rs` — P2.2.7 (incl. test).
12. `src/persistence/checkpoint_snapshot.rs` — P2.2.8.
13. `src/persistence/timer_reader.rs` — P2.2.9.
14. `src/persistence/timer_repository.rs` — P2.2.10 (overwrite placeholder).
15. `src/persistence/settings_repository.rs` — P2.2.11 (overwrite placeholder).
16. `src/persistence/checkpoint_repository.rs` — P2.2.12 (overwrite placeholder).
17. `src/persistence/mod.rs` — P2.2.13 (replace full content).
18. `src/persistence/tests/mod.rs`, `fixtures.rs`, `timer_round_trip_tests.rs`, `timer_transition_tests.rs`, `settings_repository_tests.rs`, `checkpoint_repository_tests.rs` — P2.3.
19. Self-check: grep `unwrap(|expect(|panic!` in `src/persistence/` and `src/domain/` excluding test modules; line counts with `(Get-Content)` is PowerShell: DO NOT use. Use `wc -l` via bash (`wc -l src/persistence/*.rs src/persistence/tests/*.rs src/domain/*.rs`).

### P2.5 Container gate (authoritative)

1. `alpine-vm_vm_status` — must report running and SSH reachable. If not: STOP and report.
2. `alpine-vm_vm_run_command`: `command`: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`, `timeoutMs`: `900000`.
3. Success: `exitCode` 0 AND output contains `ALL CHECKS PASSED`.
4. If output lacks cargo stderr: `alpine-vm_vm_run_command` `ls /multi-time-counter/logs/checks`, then `cat` the newest log; confirm `PASS fmt-check`, `PASS check`, `PASS test`, `PASS clippy`.
5. `FAIL fmt-check`: run `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`, then repeat step 2 once.
6. Any other failure, or any `result_large_err` / `dead_code` clippy finding: STOP and report check name, log path, and the compiler message. Do NOT add `#[allow]`, weaken lints, or delete tests.
7. Test-count expectation: all PART 1 tests + the new tests listed in P2.1.2, P2.1.1, P2.2.3, P2.2.7, P2.3 pass.

### P2.6 Commit (host git via `bash`, one command per call, no chaining)

1. `git status` — review. Expected modified: `src/domain/domain_error.rs`, `src/domain/timer.rs`, `src/domain/mod.rs`, `src/persistence/schema.rs`, `src/persistence/timer_repository.rs`, `src/persistence/settings_repository.rs`, `src/persistence/checkpoint_repository.rs`, `src/persistence/mod.rs`. Expected untracked: `src/domain/timer_record.rs`, `src/persistence/statements.rs`, `src/persistence/storage_codes.rs`, `src/persistence/stored_timer.rs`, `src/persistence/timer_transition.rs`, `src/persistence/event_insert.rs`, `src/persistence/timer_update_error.rs`, `src/persistence/checkpoint_snapshot.rs`, `src/persistence/timer_reader.rs`, `src/persistence/tests/` (6 files). The plan file and `logs/` are NOT committed.
2. `git add src/domain/domain_error.rs src/domain/timer.rs src/domain/timer_record.rs src/domain/mod.rs src/persistence/schema.rs src/persistence/statements.rs src/persistence/storage_codes.rs src/persistence/stored_timer.rs src/persistence/timer_transition.rs src/persistence/event_insert.rs src/persistence/timer_update_error.rs src/persistence/checkpoint_snapshot.rs src/persistence/timer_reader.rs src/persistence/timer_repository.rs src/persistence/settings_repository.rs src/persistence/checkpoint_repository.rs src/persistence/mod.rs src/persistence/tests/mod.rs src/persistence/tests/fixtures.rs src/persistence/tests/timer_round_trip_tests.rs src/persistence/tests/timer_transition_tests.rs src/persistence/tests/settings_repository_tests.rs src/persistence/tests/checkpoint_repository_tests.rs`
3. `git diff --cached --name-only` — must equal exactly the paths in step 2. Otherwise `git restore --staged <path>` for extras, re-check.
4. `git commit -m "feat(persistence): add repositories and timer round-trip"`
5. `git log --oneline -1` — confirm message.
- Forbidden: push, branch/switch/checkout -b, merge, tag, amend, `--no-verify`, `git config`, any `Cargo.toml`/`Cargo.lock` change, version bump.

### P2.7 Acceptance criteria (mapped to `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` Task 3)

| TODO bullet | Covered by | Check |
|---|---|---|
| `rusqlite` with `bundled` | Cargo.toml already has it (no change) | `Cargo.toml` unchanged |
| Data file in platform local data dir | OUT of scope (see P2.8) | — |
| Schema: timers, timer_events, settings, checkpoint | PART 1 schema + repos | round-trip tests |
| Typed storage errors | `StorageError`, `TimerUpdateError` | tests in P2.2.3, P2.2.7, P2.3 |
| Timestamp-accurate writes | caller-supplied `UnixSeconds` written in the same transaction (D12) | transition tests |
| Unit tests for round-trips in-memory, run in container | P2.3 | gate `ALL CHECKS PASSED` |

Plus:
- [ ] `TimerRepository::save/load_by_id/list_by_state/apply_transition` exist with exact signatures in P2.2.10.
- [ ] `Timer::from_record` exists; `validate_record` rejects every case in P2.1.2 tests.
- [ ] Full lifecycle round-trip test passes with `loaded.timer() == &expected`.
- [ ] FK tests pass (orphan event rejected; delete cascades).
- [ ] `SettingsRepository` and `CheckpointRepository` APIs as in P2.2.11–12; tests pass.
- [ ] No production `unwrap`/`expect`/`panic!`/`todo!`.
- [ ] Container gate exit 0 + `ALL CHECKS PASSED`.
- [ ] One commit with the exact path list in P2.6.
- [ ] No `Cargo.toml`, `Cargo.lock`, `.agent/`, `docs/`, `src/main.rs` changes.

### P2.8 Scope exclusions (do NOT implement)

- No UI, no `src/main.rs`, no egui code.
- No application-level checkpoint restore (Wave 4).
- No data-dir / platform path resolution (Wave 2 wires the real path; repositories take a `Connection`).
- No timezone conversion or OS timezone reading.
- No default settings values (Wave 5).
- No search, filter, delete API for timers (the only delete path is raw SQL in a test).
- No `TimerId` domain type (D6).
- No change to `SCHEMA_VERSION` (stays 1).
- TODO Task 3 is NOT marked `[DONE]` by this plan (done after the commit, by the caller).
- Task 5 docs (`.agent/project-structure.md`, `.agent/project-info/architecture.md`) are NOT updated here.

### P2.9 Style limits (apply to every new/edited file)

- File ≤ 200 lines including tests; target < 125 non-blank non-import lines. Tests in their own files under `tests/`.
- Method/function body ≤ 50 lines; each listed function is far below.
- ≤ 2 parameters per function; multi-value inputs use DTO structs (`TimerRecord`, `TimerTransition`, `EventInsert`, `CheckpointSnapshot`).
- Nesting depth ≤ 2; the `for` loop in `save` is depth 1.
- Boolean conditions: one section each; compound checks use tuple `match` or helper fns.
- Private by default; `pub(super)` only where listed; `pub` only where listed.
- SQL: DML only in `statements.rs`; DDL only in `schema.rs`.
- No `unwrap`/`expect`/`panic!`/`unreachable!`/`todo!` in non-test code; no indexing that can panic.
- No commented-out code; no comments beyond the one-line module doc comment per file.
- rustfmt style, 4-space indent, trailing commas, lines ≤ 100 chars.
- Clippy `-D warnings`: do not leave unused `pub(super)` items (dead code). Every item listed in this plan is used.

<!-- END OF PLAN -->
