#!/bin/bash
# Runs every proof that needs only the engine and the samples:  proof/all.sh ENGINE [FOLDER_WITH_THE_SAMPLES]
# ENGINE: proof/unproven.sh (the program) or proof/module.sh (the web module): both also show formulas that are not confirmed yet. The real program, without --unproven,
# is asked by gate.py and fixtures.py: set PROGRAM for that. PUBLISHED=FILE.wasm asks the module of the page the same. With EXAMPLE=FOLDER also the example of the page.
cd "$(dirname "$0")/.." || exit 1
E="$1"; S="${2:-samples/out}"; W="$(mktemp -d)"; P=python3; L=proof/like-measured.tsv; bad=0
# ONLY="blame better" runs just these parts (first word of the names below), so that a slow run can be split.
go() { [ -z "$ONLY" ] || [[ " $ONLY " == *" ${1%%[ ,]*} "* ]] || return 0; echo "--- $1"; shift; "$@" > "$W/out" 2>&1; c=$?; grep -v '^ok' "$W/out" | tail -${LINES_EACH:-4}; [ $c = 0 ] || { echo "exit $c"; bad=1; }; }
go illnesses $P -I proof/check_illnesses.py "$E" "$W/a"
go blame $P -I proof/blame.py "$E" "$W/b"
go stranger $P -I proof/stranger.py "$E" "$W/m"
go samples $P -I proof/samples_truth.py "$E" "$S"
go better $P -I proof/better.py "$E" "$W/c" "${BETTER:-1500}" 200001
go "advice, followed" $P -I proof/after_advice.py "$E" "$W/d" $L "$S"
go copies $P -I proof/copies.py "$E" "$W/e"
go details $P -I proof/details.py "$E" "$W/l"
[ -n "$PROGRAM" ] && go gate $P -I proof/gate.py "$PROGRAM" "$S" $L
[ -n "$PUBLISHED" ] && MODULE="$PUBLISHED" go "gate of the module" $P -I proof/gate.py "$PWD/proof/module.sh" "$S" $L --module
[ -n "$PROGRAM" ] && [ -d "$S/more" ] && go fixtures $P -I proof/fixtures.py "$PROGRAM" "$S"
go report $P -I proof/check_report.py "$E" "$W/f"
go random $P -I proof/slow.py "$E" "$W/g" "${RANDOM_BOOKS:-600}" 300001
go damage $P -I proof/damage.py "$E" "$W/h" "${DAMAGE:-1000}"
go different $P -I proof/many_different.py "$E" "$W/i"
go "chain, large" $P -I proof/large_chain.py "$E" "$W/k"
go "publish, may we" $P -I proof/test_may_publish.py
go "page of prices" $P -I tools/take_prices.py --page --check
[ -n "$EXAMPLE" ] && go example $P -I "${CHECK:-samples/check_example.py}" "$E" $L "$EXAMPLE"
rm -rf "$W"; [ $bad = 0 ] && echo "all proofs right" || echo "SOMETHING IS WRONG"; exit $bad
