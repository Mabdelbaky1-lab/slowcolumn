#!/bin/bash
# The web module as ENGINE for the proofs, with the options of the program. It has to be built with the feature "proofs" (node tools/build.mjs --proofs), which gives
# better formulas that the real program has not confirmed yet. MODULE=FILE.wasm takes another module, for example the one that is inside the page.
root="$(cd "$(dirname "$0")/.." && pwd)"
exec node "$root/crates/web/run.mjs" "${MODULE:-$root/target/proofs/wasm32-unknown-unknown/release/engine_web.wasm}" "$@"
