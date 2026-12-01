#!/usr/bin/env bash
# Runs every example command and compares its output with the
# committed .txt file beside it. Run it from the root of a clone.
# It uses the stickler on PATH, or STICKLER=path/to/stickler.
set -u
cd "$(dirname "$0")/.."
bin="${STICKLER:-stickler}"
command -v "$bin" >/dev/null || { echo "stickler not found, set STICKLER or put it on PATH" >&2; exit 2; }

# command, input, committed output (- for none), expected exit status
cases='
check smelly.diff - 1
check clean.diff - 0
check large_check.diff - 1
borderline borderline.json borderline.txt 0
categories categories.json categories.txt 0
census census.json census.txt 0
choices choices.json choices.txt 0
contested contested.json contested.txt 0
files files.json files.txt 0
flags flags.json flags.txt 0
grounds grounds.json grounds.txt 0
judgements judgements.json judgements.txt 0
models models.json models.txt 0
outcomes outcomes.json outcomes.txt 0
pattern pattern.json pattern.txt 0
rejudged rejudged.json rejudged.txt 0
shapes shapes.json shapes.txt 0
split split.json split.txt 0
standings standings.json standings.txt 0
states states.json states.txt 0
verdicts verdicts.json verdicts.txt 0
render recorded_review.json recorded_review.txt 1
review borderline_review.json borderline_review.txt 1
review change_set.json change_set_review.txt 1
review contested_set.json contested_review.txt 1
review rejudged_set.json rejudged_set.txt 1
'

pass=0
fail=0
while read -r cmd input golden want; do
  [ -z "$cmd" ] && continue
  if [ "$golden" = "-" ]; then
    out="$("$bin" "$cmd" "examples/$input" >/dev/null; echo "exit $?")"
    expected="exit $want"
  else
    out="$("$bin" "$cmd" "examples/$input"; echo "exit $?")"
    expected="$(cat "examples/$golden"; echo "exit $want")"
  fi
  if [ "$out" = "$expected" ]; then
    pass=$((pass + 1))
  else
    fail=$((fail + 1))
    echo "differs, stickler $cmd examples/$input against ${golden/#-/its exit status}"
  fi
done <<< "$cases"

echo "examples matching, $pass of $((pass + fail))"
[ "$fail" -eq 0 ]
