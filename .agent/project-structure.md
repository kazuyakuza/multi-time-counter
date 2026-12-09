# Project Structure

# Folders in src/

(no folders yet; `src/` holds only `main.rs`, the Wave 0 placeholder eframe window)

# Other folders

- .agent/ - agent context: project-info/ (brief, product, architecture, tech, context, instructions), todos/ (wave TODO files), workflow indexes and this structure map
- .kilo/ - Kilo Code integration: agents/, rules/, commands/ and plans/
- .opencode/ - opencode integration: agents/, commands/ and opencode.json
- docs/ - Documentation files (how-to-set-up-git.md, how-to-write-todo-files.md, build.md; planned: build-windows.md Wave 6, operator-validation.md Wave 6, egui UI conventions note Wave 2)
- scripts/ - container dev-check harness (dev-checks.sh; LF line endings enforced by .gitattributes)

# Root files

- AGENTS.md - AI agent onboarding
- README.md - project readme (TempusDeck)
- LICENSE - MIT license (2026 kazuyakuza)
- CHANGELOG.md - Keep a Changelog format; stays empty until MVP v1.0.0
- .gitignore / .ignore / .kilocodeignore - exclusion lists (git, opencode ignore plugin, codebase indexing)
- Cargo.toml - Rust package `tempusdeck` 0.1.0 (edition 2021; eframe, egui, rusqlite with bundled feature)
- Cargo.lock - tracked lockfile; all harness cargo checks use --locked
- Dockerfile - container image `rust:1.99.1-bookworm` with rustfmt, clippy, MinGW-w64 x86_64 and the x86_64-pc-windows-gnu target
- docker-compose.yml - service `rust` (image tempusdeck-rust:latest); project bind mount and named volume tempusdeck-target for build artifacts
- .gitattributes - pins `*.sh text eol=lf`
