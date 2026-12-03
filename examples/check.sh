#!/usr/bin/env bash
# Runs every example command and compares its output with the
# committed .txt file beside it. Run it from the root of a clone.
# It uses the stickler binary on PATH, or STICKLER=path/to/stickler.
set -u

raw_bin="${STICKLER:-stickler}"
if [[ "$raw_bin" == */* ]]; then
  if [ ! -f "$raw_bin" ] || [ ! -x "$raw_bin" ]; then
    echo "stickler executable not found at $raw_bin" >&2
    exit 2
  fi
  bin="$(cd "$(dirname "$raw_bin")" && pwd)/$(basename "$raw_bin")"
else
  bin="$(type -P "$raw_bin" || true)"
  if [ -z "$bin" ] || [ ! -x "$bin" ]; then
    echo "stickler not found, set STICKLER or put it on PATH" >&2
    exit 2
  fi
fi

cd "$(dirname "$0")/.." || exit 2

# command, input, committed output (- for diff smoke check), expected exit status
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

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT INT TERM

pass=0
fail=0
while read -r cmd input golden want; do
  [ -z "$cmd" ] && continue
  "$bin" "$cmd" "examples/$input" >"$tmp_dir/out" 2>"$tmp_dir/err"
  rc=$?
  if [ "$golden" = "-" ]; then
    marker="Verdict, accepted"
    [ "$want" -eq 1 ] && marker="Objections,"
    if [ "$rc" -eq "$want" ] && [ ! -s "$tmp_dir/err" ] && grep -q "$marker" "$tmp_dir/out"; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      echo "differs, stickler $cmd examples/$input against exit $want ($marker)"
    fi
  else
    if [ ! -r "examples/$golden" ]; then
      fail=$((fail + 1))
      echo "missing golden file examples/$golden"
    elif [ "$rc" -eq "$want" ] && [ ! -s "$tmp_dir/err" ] && cmp -s "$tmp_dir/out" "examples/$golden"; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      echo "differs, stickler $cmd examples/$input against $golden"
    fi
  fi
done <<< "$cases"

echo "examples matching, $pass of $((pass + fail))"
[ "$fail" -eq 0 ]
