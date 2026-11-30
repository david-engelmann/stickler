#!/usr/bin/env bash
# The terminal demo session. It types each command, runs it for real
# with the stickler binary on PATH, and pauses so the output can be
# read. docs/DEMO.md records it with asciinema and renders it with agg.
set -u

type_command() {
  printf '\033[1;33m$\033[0m '
  local text="$1" i
  for ((i = 0; i < ${#text}; i++)); do
    printf '%s' "${text:i:1}"
    sleep 0.04
  done
  sleep 0.5
  printf '\n'
}

run() {
  type_command "$1"
  eval "$1"
  sleep "${2:-2}"
}

cd "$(dirname "$0")/../.."
command -v stickler >/dev/null || { echo "stickler is not on PATH" >&2; exit 2; }

run 'stickler check examples/smelly.diff; echo "exit $?"' 3
run 'stickler check examples/clean.diff; echo "exit $?"' 2
run 'clear' 0
run 'stickler contested examples/contested.json' 4
