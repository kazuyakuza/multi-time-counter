# Project Structure

# Folders in src/

(empty — implementation not started; Wave 0 creates the Cargo skeleton)

# Other folders

- .agent/ - agent context: project-info/ (brief, product, architecture, tech, context, instructions), todos/ (wave TODO files), workflow indexes and this structure map
- .kilo/ - Kilo Code integration: agents/, rules/, commands/ and plans/
- .opencode/ - opencode integration: agents/, commands/ and opencode.json
- docs/ - Documentation files (how-to-set-up-git.md, how-to-write-todo-files.md; planned: build.md Wave 0, build-windows.md Wave 6, operator-validation.md Wave 6, egui UI conventions note Wave 2)

# Root files

- AGENTS.md - AI agent onboarding
- README.md - project readme (TempusDeck)
- LICENSE - MIT license (2026 kazuyakuza)
- CHANGELOG.md - Keep a Changelog format; stays empty until MVP v1.0.0
- .gitignore / .ignore / .kilocodeignore - exclusion lists (git, opencode ignore plugin, codebase indexing)

# Planned (Wave 0)

- Cargo.toml / Cargo.lock / src/main.rs - Rust package `tempusdeck`, version starts 0.1.0
- Dockerfile / docker-compose.yml - container build harness (rust:1.82, MinGW-w64)
- scripts/dev-checks.sh - fmt/check/test/clippy harness
- .gitattributes - *.sh text eol=lf
