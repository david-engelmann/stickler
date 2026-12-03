#!/usr/bin/env bash
set -u
cd "$(dirname "$0")/.."

if [ -n "${STICKLER:-}" ]; then
  bin="${STICKLER}"
  if [ ! -x "$bin" ]; then
    echo "explicit STICKLER binary is not executable at $bin" >&2
    exit 2
  fi
else
  target_dir="${CARGO_TARGET_DIR:-./target}"
  if [ -x "$target_dir/release/stickler" ]; then
    bin="$target_dir/release/stickler"
  elif [ -x "$target_dir/release/stickler.exe" ]; then
    bin="$target_dir/release/stickler.exe"
  elif command -v stickler >/dev/null 2>&1; then
    bin="$(command -v stickler)"
  else
    cargo build --release --locked --bin stickler || exit 2
    if [ -x "$target_dir/release/stickler" ]; then
      bin="$target_dir/release/stickler"
    elif [ -x "$target_dir/release/stickler.exe" ]; then
      bin="$target_dir/release/stickler.exe"
    else
      echo "no binary built at $target_dir/release/stickler" >&2
      exit 2
    fi
  fi
fi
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

tmp_out=""
trap 'rm -f "${tmp_out:-}"' EXIT INT TERM
pass=0
fail=0
while read -r cmd input golden want; do
  [ -z "$cmd" ] && continue
  if [ "$golden" = "-" ]; then
    "$bin" "$cmd" "examples/$input" >/dev/null
    rc=$?
    if [ "$rc" -eq "$want" ]; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      echo "FAIL stickler $cmd examples/$input (exit $rc, expected $want)"
    fi
  else
    tmp_out="$(mktemp)"
    "$bin" "$cmd" "examples/$input" >"$tmp_out"
    rc=$?
    if [ "$rc" -eq "$want" ] && cmp -s "$tmp_out" "examples/$golden"; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      echo "FAIL stickler $cmd examples/$input against examples/$golden (exit $rc, expected $want)"
    fi
    rm -f "$tmp_out"
  fi
done <<< "$cases"

echo "examples matching, $pass of $((pass + fail))"
[ "$pass" -gt 0 ] && [ "$fail" -eq 0 ]
