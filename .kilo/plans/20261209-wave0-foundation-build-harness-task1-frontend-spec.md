# Front-end Technical Specification — Wave 0, Task 1: TempusDeck Placeholder Window

> Workflow step: 4.1a (front-end technical spec) for Task 1 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`
> Plan: `.kilo/plans/20261209-wave0-foundation-build-harness.md` (Task 1 section)
> Date: 2026-12-09
> Implementer restriction: JUNIOR (50%) — everything structural is decided here;
> latitude is limited to trivial local naming explicitly marked in §9.

[Project Info: Active]

## 1. Scope

**In scope (this task only):**

- GUI-relevant dependency declarations in `Cargo.toml` (eframe/egui; rusqlite listed for completeness).
- One new source file `src/main.rs`: a minimal eframe app that opens a native
  window titled "TempusDeck" showing a static placeholder. Its purpose is to
  validate that the GUI dependency chain compiles and links inside the Linux
  container (validated by the Wave 0 harness in Tasks 2–4).

**Out of scope (later waves — MUST NOT appear in this task's code):**

- No tabs (Running / History / Settings), no timer cards, no buttons, no dialogs.
- No timers, no domain model, no database usage, no settings, no hourly rate.
- No custom fonts, icons, styling, or theming.
- No exit-confirm or crash-recovery behavior.
- No additional source files or module folders (`src/` gets exactly `main.rs`).

## 2. Toolchain & dependency constraints

- Toolchain is pinned at **Rust 1.82** (container image, Task 2) → crate
  **edition `2021`** (edition 2024 requires a newer toolchain).
- Exact eframe/egui versions are **decided in step 4.1b** (latest versions whose
  MSRV ≤ 1.82, verified via Context7/crates.io during that step). This spec does
  not pin them; every code shape below is written against the version 4.1b pins.
- Verified via Context7 (2026-12-09): eframe `main` is at 0.37.0 with
  `rust-version = 1.95` — therefore the 4.1b pin **will** be an older release
  line. Older lines expose `eframe::App::update(&mut self, ctx: &egui::Context,
  frame: &mut eframe::Frame)`; the newest lines renamed it to `ui(ui, frame)`.
  Use the API of the version pinned in 4.1b (decision rule in §6).
- `eframe` re-exports `egui`; the import convention for this project is
  `use eframe::egui;`. The `egui` crate is additionally declared as a direct
  dependency because the TODO requires it and later waves import it directly.
- `rusqlite` (`bundled` feature) is added now per TODO to validate the C build
  in the container; this task's UI code must not use it at all.

## 3. Files touched (complete list)

| File | Action | Notes |
|---|---|---|
| `Cargo.toml` | create | package + dependencies (§4) |
| `src/main.rs` | create | full app code (§5–§6) |
| `Cargo.lock` | generated | must be committed (tracked; never gitignored) |

No other files may be created or modified in this task. `Cargo.lock` is not
covered by the current `.gitignore` — confirm with `git status` before commit.

## 4. `Cargo.toml` contract

```toml
[package]
name = "tempusdeck"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "<PIN-FROM-4.1b>"
egui = "<PIN-FROM-4.1b>"
rusqlite = { version = "<PIN-FROM-4.1b>", features = ["bundled"] }
```

- `<PIN-FROM-4.1b>` = the exact version requirements selected in step 4.1b
  (MSRV ≤ 1.82). Do not guess versions during implementation.
- Keep eframe **default features** (default renderer + default fonts); add no
  feature flags and no `default-features = false`.
- No `[profile.*]`, no workspace section, no other tables in this task.

## 5. Application structure contract (`src/main.rs`)

Single-file, single-struct application:

1. Import: `use eframe::egui;` (the only import needed).
2. Struct: `TempusDeckApp` — a unit struct (no fields) deriving `Default`.
3. Inherent impl with constructor `fn new(cc: &eframe::CreationContext<'_>) -> Self`
   that ignores `cc` for now (name the parameter `_cc`; Wave 2 will use it).
   Body: `Self::default()`.
4. Trait impl `eframe::App for TempusDeckApp` containing only the frame callback
   defined in §6.
5. `fn main() -> eframe::Result`:
   - Build `eframe::NativeOptions` with **only** the `viewport` field customized:
     ```rust
     let native_options = eframe::NativeOptions {
         viewport: egui::ViewportBuilder::default()
             .with_title("TempusDeck")
             .with_inner_size([600.0, 400.0]),
         ..Default::default()
     };
     ```
   - Call:
     ```rust
     eframe::run_native(
         "TempusDeck",
         native_options,
         Box::new(|cc| Ok(Box::new(TempusDeckApp::new(cc)))),
     )
     ```
   - `main` ends with this call (tail expression; no `Ok(())` wrapper needed).

## 6. Placeholder UI content (exact)

Frame callback — use the variant matching the version pinned in 4.1b:

- **Variant A (any eframe with MSRV ≤ 1.82 — the expected case):**

  ```rust
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
      egui::CentralPanel::default().show(ctx, |ui| {
          ui.heading("TempusDeck");
          ui.label("Placeholder - full app shell arrives in Wave 2.");
      });
  }
  ```

- **Variant B (only if 4.1b somehow pins a very new eframe that replaced
  `update` with `ui(ui, frame)`):** same body, adapted to that signature.

Decision rule: read the `eframe::App` trait of the pinned version and implement
the required method; do not implement both.

Content rules:

- Exactly one `egui::CentralPanel` filling the window, containing exactly:
  - one `ui.heading("TempusDeck")` (the required "TempusDeck" placeholder), and
  - one `ui.label(...)` secondary line with the wording above (ASCII hyphen, no
    em dash — keeps the default egui font subset safe).
- No other widgets, panels, layout calls, `request_repaint`, styling, or state.
- `_frame` (and `_cc` in `new`) use underscore-prefixed names so the build stays
  clean under `clippy -D warnings`.

## 7. Behavior contract

- Window: title **"TempusDeck"**, initial inner size **600 × 400 px**,
  resizable (default); all other `NativeOptions` at defaults (glow renderer,
  default fonts; no persistence feature enabled).
- Closing the window exits the process normally. No exit-confirmation logic
  (that is Wave 4/5 scope, behind a settings flag).
- The UI is static; no repaint scheduling is needed.

## 8. Project code rules compliance (pre-checked by this spec)

- `prefer-private-members`: struct has no members; nothing public beyond `main`.
- `max-lines-per-file` / `max-lines-per-method` / `max-depth` /
  `max-arguments-per-method`: trivially satisfied (~30 lines total, bodies ≤ 5).
- `no-commented-code` / `self-documenting-code`: no comments required; names as
  specified.
- `single-section-boolean-conditions`: no conditionals at all.
- Author files with real newlines; no trailing whitespace.

## 9. Implementer latitude (50% restriction)

Allowed: nothing beyond choosing local helper variable names inside `main` if
the implementer splits the options construction (e.g., naming the options
binding), provided the shapes in §5–§6 are preserved.

Not allowed: renaming the struct, changing window title/size/content, adding
files, modules, widgets, dependencies, features, or comments.

## 10. Acceptance criteria (checked in step 4.5a)

1. `Cargo.toml` matches §4 exactly (name/version/edition; the 4.1b version pins;
   `rusqlite` carries `features = ["bundled"]`; no extra tables/features).
2. `src/main.rs` matches §5–§6: single import, `TempusDeckApp` + `new(_cc)` +
   one frame-callback method with one `CentralPanel` (heading + label) + `main`
   with viewport title/size as specified. No other UI or logic present.
3. No TODO/FIXME comments, no commented-out code, no dead code.
4. `Cargo.lock` exists and is tracked (`git status` lists it as a new file to
   commit, not ignored); only the three files from §3 appear as changes.
5. Code is expected to pass the Wave 0 harness (`cargo fmt --check`, `check`,
   `test`, `clippy -D warnings`, all `--locked`) — actual container validation
   happens in Task 4 and is out of scope for this spec's verification.
6. `rusqlite` is referenced nowhere in `src/`.

## 11. Conventions to carry into Wave 2 (from this placeholder)

- `TempusDeckApp` remains the `eframe::App` root type; Wave 2 adds fields (tab
  state, domain handles) rather than introducing a new root type.
- Import convention: single `use eframe::egui;`.
- Viewport title stays "TempusDeck"; window size/position management becomes
  app-managed later (the brief requires user-resizable windows for both layout
  orientations).
- Immediate-mode pattern established here: root `CentralPanel`, UI reads state
  every frame, no retained widget tree.
- Boundary precedent (architecture.md): UI code never touches SQLite directly —
  the placeholder contains zero `rusqlite` usage, and Wave 2 keeps that split.
