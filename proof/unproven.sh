#!/bin/bash
# The program as ENGINE for the proofs: it also gives better formulas that the real program has not confirmed yet.
root="$(cd "$(dirname "$0")/.." && pwd)"
exec "$root/target/release/$(sed -n 's/.*"command": *"\([^"]*\)".*/\1/p' "$root/project.json")" "$@" --unproven
