<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/stickler-lockup-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/stickler-lockup-light.svg">
    <img alt="stickler" src="media/stickler-lockup-light.svg" width="380">
  </picture>
</p>

# Stickler Documentation

Stickler is a command line tool that reviews code against named rules, checks a diff with a built in checker, and prints readings over verdicts that decision model routes recorded while judging a change set against those rules.

<p align="center">
  <img alt="stickler checking two example diffs and reading a contested set" src="media/money-shot.gif" width="840">
</p>

The demo above is a recorded session of real stickler runs over the files under examples. [DEMO.md](demo.md) shows how to record it again.

## Documentation Map

| Document | What it covers |
| --- | --- |
| [THESIS.md](thesis.md) | Architectural thesis for deterministic multi-agent orchestration and the Spectacle Line |
| [GUIDE.md](guide.md) | Installation, 60-second walkthrough, categorized command matrix, and multi-agent pipeline recipes |
| [COOKBOOK.md](cookbook.md) | Five-stage closed-loop Spectacle pipeline (`myriad` -> `grandjury` -> `deadheat` -> `stickler` -> `paceghost`), reusable GitHub Action, and `man` page |
| [ARCHITECTURE.md](architecture.md) | Four-stage processing pipeline, module map, exact arithmetic guarantees, and input fencing |
| [COMPARISON.md](comparison.md) | Spectacle Line 5-tool boundary matrix and comparison against cloud eval SaaS and scripts |
| [PERFORMANCE.md](performance.md) | Measured release binary size, sub-100ms benchmark latencies, and parser memory bounds |
| [FAQ.md](faq.md) | Scope boundaries, exit codes (`0`, `1`, `2`, `120`), determinism, and troubleshooting |
| [DEMO.md](demo.md) | How the terminal demo is recorded from real `stickler` runs and rendered as a GIF |
| [FORMATS.md](formats.md) | Normative version 1 JSON and text input schemas, field rules, and minimal examples |
| [examples/README.md](https://github.com/david-engelmann/stickler/blob/main/examples/README.md) | Tour of the synthetic example fixtures, golden outputs, and `examples/verify.sh` |
| [rust/examples/quickstart.rs](https://github.com/david-engelmann/stickler/blob/main/rust/examples/quickstart.rs) | Runnable in-memory Rust library quickstart (`cargo run --example quickstart`) |
| [schemas/](https://github.com/david-engelmann/stickler/tree/main/schemas) | Draft 2020-12 JSON Schema definitions (`*.schema.json`) for IDE autocomplete and CI validation |
| [completions/](https://github.com/david-engelmann/stickler/tree/main/completions) | Ready-to-source `bash`, `zsh`, `fish`, and `PowerShell` tab-completion scripts |
| [man/stickler.1](https://github.com/david-engelmann/stickler/blob/main/man/stickler.1) | Offline `man(1)` manual page covering synopsis, commands, exit codes, and examples |
| [action.yml](https://github.com/david-engelmann/stickler/blob/main/action.yml) | Root composite GitHub Action for installing and running checks in CI workflows |
| [CONTRACT.md](https://github.com/david-engelmann/stickler/blob/main/CONTRACT.md) | Normative behavioural specification and numbered round obligations |
| [CHANGELOG.md](https://github.com/david-engelmann/stickler/blob/main/CHANGELOG.md) | Release history and packaging milestones |

## Design Guarantees

- **Pure offline execution.** `stickler` makes zero network calls, spawns no background daemons, and mutates none of the diffs or JSON files handed to it.
- **Exact rational thresholds.** Verdict confidence floors (`0.5`) and collection counts run without floating-point rounding drift.
- **Whole-input defect reporting.** Malformed JSON inputs return structured defect lists naming every reachable schema violation before printing a single report line.
- **Single-line output fencing.** Checked label fields reject unpaired UTF-16 surrogates and line breaks (`\n` and `\r`) during validation, while free-text review fields (`flaw`, `rewrite`, and `standard`) fence embedded line breaks during rendering so untrusted strings cannot forge extra report or summary lines, though operators displaying untrusted text directly in a terminal should still pipe output through a pager or sanitizer.

## The Spectacle Line

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-showcase-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-showcase-light.svg">
    <img alt="The Spectacle Line five-repository portfolio overview" src="media/spectacle-showcase-light.svg" width="880">
  </picture>
</p>
