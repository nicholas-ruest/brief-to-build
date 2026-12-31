#!/usr/bin/env bash
# The single verification command: `npm run verify`. Any failure stops the run.
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$*"; }

step "Rust format";   cargo fmt --all -- --check
step "Clippy";        cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
step "Rust tests";    cargo test --workspace --all-features --locked
step "Held-out triage result"
cargo test -q -p btb-intake --test heldout --locked -- --nocapture | grep RESULT
step "Release build"; cargo build --workspace --release --locked
step "Rust docs";     RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
step "RustSec";       cargo audit
step "npm audit";     npm audit --omit=dev
step "Web build (WASM, typecheck, bundle)"; npm run build
step "Lint";          npm run lint
step "Frontend unit"; npm run test:unit
step "Browser journeys (desktop and mobile)"; npm run test:e2e
printf '\nAll checks passed.\n'
