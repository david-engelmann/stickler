# Two-Tier Adjudication and the Cost of Ambiguity

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="media/spectacle-arc-light.svg" width="840">
  </picture>
</p>

## Why Pure Linters and Pure LLM Reviewers Both Fail Alone

Modern AI code review suffers from a persistent architectural split. Teams either wire an LLM directly onto every pull request diff or rely exclusively on static linters. Both extremes fail in predictable ways.

- **Sending raw diffs straight to frontier models** burns thousands of tokens catching trivial mechanical defects (`except:`, `def f(x=[]):`, stray `print(...)` calls, `foo = ...` placeholders), while stochastic sampling causes the same diff to pass at noon and fail five minutes later.
- **Relying solely on rigid static rules** breaks down the moment a pattern depends on surrounding intent. Catching `except BaseException:` inside a top-level worker supervisor may be deliberate fault isolation, whereas the exact same line inside a helper function swallows `KeyboardInterrupt` and `SystemExit`.

Stickler resolves that tension by splitting code review into **two explicit epistemic tiers** inside a single `1,039 KiB` pure-Rust binary.

| Epistemic question | Wrong collapse | Spectacle instrument | Core invariant |
| --- | --- | --- | --- |
| What does the search space look like before candidate answers exist? | Forcing early majority votes or head-to-head races that prune novel branches | [myriad](https://github.com/david-engelmann/myriad) | `open`, `taken` (`+ finding`), and `abandoned` (`+ reason`) trees with `dibs` worker claims that never declare a winner |
| Does this diff violate unambiguous hygiene or sit on a contextual boundary? | Paying frontier models to catch `except:` or letting rigid regexes reject intentional idioms | [stickler](https://github.com/david-engelmann/stickler) | Six zero-token deterministic smell rules paired with confidence-gated model escalation on three borderline patterns |
| What does a diverse panel conclude on a finite choice without forced guessing? | Simple majority voting over uncalibrated guesses that turns coin-flips into fake certainty | [grandjury](https://github.com/david-engelmann/grandjury) | Sub-`0.5` confidence responses convert to explicit abstentions, spoiled ballots stay isolated, and shares stay exact `Ratio<BigInt>` |
| Which of two concrete implementations actually wins on the task? | Single-sample `pass@1` leaderboards that confound harness jitter with model strength | [deadheat](https://github.com/david-engelmann/deadheat) | Paired workspace duels where `green` beats non-`green`, `<= 5%` gaps require `>= 0.8` adjudication, and loser patches survive via `adopt` |
| Will an active run finish inside its rate-limit or latency window? | IEEE-754 floating-point dashboards that drift across hosts and miss mid-run burn cliffs | [paceghost](https://github.com/david-engelmann/paceghost) | Arbitrary-precision `BigRational` checkpoint projections (`usage * window / elapsed`), standing ghosts, and multi-day meet order statistics |

## Tier 1 Zero-Token Lexical Certainty (`stickler check`)

Under `CK-1` through `CK-6`, Stickler's built-in checker scans added diff hunks at over `11,500` diffs per second on a single core with zero network calls and zero token spend. Six Python smell shapes trigger immediate rejection (`Verdict, sent back`, exit status `1`).

1. **`bare except`** catches `except:` clauses that swallow system-exiting signals without naming an exception type.
2. **`print call`** flags raw `print(...)` diagnostics that bypass structured logging levels and filters.
3. **`mutable default`** catches list, dict, and set literals (`[]`, `{}`, `set()`) in function signatures shared across every call.
4. **`placeholder name`** rejects prototype identifiers (`foo`, `bar`, `stuff`, `thing`, `data2`, `temp2`) left behind by hurried human or agent edits.
5. **`call default`** catches function-call defaults (`datetime.now()`, `uuid4()`) evaluated once at import time rather than per call.
6. **`class attribute`** flags mutable class-body defaults shared across instances without per-instance initialization.

Every Tier 1 objection carries four mandatory fields (`Flaw`, `Standard`, `Rewrite`, and `Category`), giving both human authors and autonomous coding loops an exact, deterministic repair target.

## Tier 2 Confidence-Gated Borderline Arbitration (`stickler review` and `contested`)

Lines that sit on the boundary between legitimate engineering and subtle bugs do not belong in an unconditional linter ban. Under `CK-7` and `CK-8`, Stickler isolates three **borderline patterns** (`near placeholder name` such as `data`, `temp`, `tmp`, `broad handler` on `BaseException`, and `shared member default` holding nested mutable containers inside tuples) and pairs them with recorded verdicts from decision-model routes.

Rather than trusting a single opaque model score, Stickler enforces three strict accounting rules over recorded route envelopes.

- **Abstention over guessing** converts any model verdict with confidence below `0.5` into an explicit abstention (`unjudged`) rather than fabricating a clean or stickler vote.
- **Visible route disagreement** surfaces diffs where two decision-model routes split (`stickler` vs `clean`) as `contested` flags rather than hiding disagreement behind an average.
- **Calibration across eighteen corpus readings** (`census`, `rejudged`, `split`, `contested`, `pattern`, `files`, `borderline`, `outcomes`, `verdicts`, `shapes`, `choices`, `categories`, `grounds`, `judgements`, `standings`, `states`, `flags`, and `models`) lets teams audit reviewer drift across prompt revisions and model upgrades with mathematical repeatability.
