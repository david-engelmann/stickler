# Examples

Every file in this directory is synthetic and written for this repository. The JSON inputs hold verdicts that decision model routes recorded in earlier rounds, so every command below runs offline and opens no network socket.

## Verify every example output

Build the release binary from the root of a clone and run `examples/verify.sh` to execute all twenty-six example checks and compare every committed `.txt` output and exit status byte for byte.

```sh
cargo build --release --bin stickler
bash examples/verify.sh
```

```text
examples matching, 26 of 26
```

The script exits with status `0` when every output and exit code matches, status `1` when any output or exit code differs, and status `2` when an explicit `STICKLER=/path/to/stickler` override is not executable or building `stickler` fails.

## Example inputs and commands

| Command | Input | Committed output | Exit status |
| --- | --- | --- | --- |
| `stickler check` | `smelly.diff` | shown in root `README.md` | `1` |
| `stickler check` | `clean.diff` | none | `0` |
| `stickler check` | `large_check.diff` | none | `1` |
| `stickler render` | `recorded_review.json` | `recorded_review.txt` | `1` |
| `stickler review` | `change_set.json` | `change_set_review.txt` | `1` |
| `stickler review` | `borderline_review.json` | `borderline_review.txt` | `1` |
| `stickler review` | `contested_set.json` | `contested_review.txt` | `1` |
| `stickler review` | `rejudged_set.json` | `rejudged_set.txt` | `1` |
| `stickler rejudged` | `rejudged.json` | `rejudged.txt` | `0` |
| `stickler split` | `split.json` | `split.txt` | `0` |
| `stickler files` | `files.json` | `files.txt` | `0` |

## Sample captured output

The commands below use the release binary from the build step above. This one prints the committed `recorded_review.txt` and exits with status 1.

```sh
./target/release/stickler render examples/recorded_review.json
```

```text
Review of orders change, recorded review
Verdict, sent back
Objections, 2

Objection 1, naming
Flaw, The added line binds the order rows to the placeholder name foo
Standard, A name says what its value holds so the reader never has to hold the assignment in memory to follow the code
Rewrite, rows = load_rows()

Objection 2, smell
Flaw, The added line catches every exception with a bare except clause
Standard, A handler names the failures it expects so the failures nobody expected still rise where they can be seen
Rewrite,     except Exception:
```

This one prints the committed `contested.txt` and exits with status 0.

```sh
./target/release/stickler contested examples/contested.json
```

```text
Contested

Set, round 2 set
No contested lines
Flags read, 0
Contested, 0

Set, pilot set
No contested lines
Flags read, 12
Contested, 0

Set, constructed round 4 example
ledger.py, line 6, near placeholder name
cache.py, line 15, near placeholder name
Flags read, 6
Contested, 2

Sets read, 3
Flags read, 18
Contested flags, 2
Sets with contested flags, 1
```

A live release build of the binary reprinted both of these byte for byte against the committed files. `examples/verify.sh` compares every committed `.txt` output and exit status the same way.

The remaining fifteen collection and taxonomy readings (`census`, `contested`, `pattern`, `borderline`, `outcomes`, `verdicts`, `shapes`, `choices`, `categories`, `grounds`, `judgements`, `standings`, `states`, `flags`, and `models`) each read `examples/<command>.json`, print `examples/<command>.txt`, and exit with status `0`.

The `*_collection.json` files, `large_collection.json`, `large_set.json`, `borderline_set.json`, and `verdicts/` hold supporting fixtures and recorded verdict envelopes exercised by the integration test suite. See [FORMATS.md](../FORMATS.md) for the normative version 1 schemas.
