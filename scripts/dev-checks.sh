#!/bin/sh
# Dev checks harness for TempusDeck.
# Invocation (inside the container, project root as working dir):
#   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
# Every check runs even if earlier ones fail. This script never modifies source files.

set -u

readonly CHECK_LOG_DIR="logs/checks"

cd "$(dirname "$0")/.." || exit 1

utc_log_suffix() {
  date -u +"%Y%m%dT%H%M%SZ"
}

log_line() {
  printf '%s\n' "$1" | tee -a "$dev_checks_log_file"
}

run_check() {
  check_name="$1"
  shift
  check_start_seconds=$(date +%s)
  "$@" >> "$dev_checks_log_file" 2>&1
  check_exit_code=$?
  check_duration_seconds=$(( $(date +%s) - check_start_seconds ))
  if [ "$check_exit_code" -eq 0 ]; then
    log_line "PASS $check_name exit=$check_exit_code ($check_duration_seconds s)"
  else
    dev_checks_failed=$((dev_checks_failed + 1))
    log_line "FAIL $check_name exit=$check_exit_code ($check_duration_seconds s)"
  fi
}

main() {
  mkdir -p "$CHECK_LOG_DIR" || exit 1
  dev_checks_log_file="$CHECK_LOG_DIR/dev-checks-$(utc_log_suffix).log"
  : > "$dev_checks_log_file" || exit 1
  dev_checks_failed=0
  log_line "dev-checks starting; log file: $dev_checks_log_file"
  run_check fmt-check cargo fmt --check
  run_check check cargo check --locked
  run_check test cargo test --locked
  run_check clippy cargo clippy --locked -- -D warnings
  if [ "$dev_checks_failed" -eq 0 ]; then
    log_line "ALL CHECKS PASSED"
    exit 0
  fi
  log_line "$dev_checks_failed CHECK(S) FAILED"
  exit 1
}

main "$@"
