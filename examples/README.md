# Examples

Every file here is synthetic and written for this repo. The JSON inputs carry verdicts that model routes recorded in earlier rounds, so every command below runs offline and calls no model.

## Check that every example still runs as written

From the root of a clone, put a built stickler on PATH and run the check script. It runs each command in the table below. Where a committed `.txt` output exists it compares the output and the exit status, and for the three `check` commands it compares the exit status.

```sh
cargo build --release --bin stickler
PATH="$PWD/target/release:$PATH" examples/check.sh
```

```text
examples matching, 26 of 26
```

The script exits with status 0 when every output matches and status 1 when any differs, naming each command whose output or exit status changed.

## The examples and their commands

| Command | Input | Committed output | Exit status |
| --- | --- | --- | --- |
| `stickler check` | `smelly.diff` | none, shown in the README | 1 |
| `stickler check` | `clean.diff` | none | 0 |
| `stickler check` | `large_check.diff` | none | 1 |
| `stickler render` | `recorded_review.json` | `recorded_review.txt` | 1 |
| `stickler review` | `change_set.json` | `change_set_review.txt` | 1 |
| `stickler review` | `borderline_review.json` | `borderline_review.txt` | 1 |
| `stickler review` | `contested_set.json` | `contested_review.txt` | 1 |
| `stickler review` | `rejudged_set.json` | `rejudged_set.txt` | 1 |
| `stickler rejudged` | `rejudged.json` | `rejudged.txt` | 0 |
| `stickler split` | `split.json` | `split.txt` | 0 |
| `stickler files` | `files.json` | `files.txt` | 0 |

## Sample captured output

`stickler render examples/recorded_review.json` prints the committed `recorded_review.txt` and exits with status 1.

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

`stickler contested examples/contested.json` prints the committed `contested.txt` and exits with status 0.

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

A live release build of the binary reprinted both of these byte for byte against the committed files. `examples/check.sh` compares every committed `.txt` output and exit status the same way.

The remaining fifteen commands, `census`, `contested`, `pattern`, `borderline`, `outcomes`, `verdicts`, `shapes`, `choices`, `categories`, `grounds`, `judgements`, `standings`, `states`, `flags`, and `models`, each read the file named after the command, such as `stickler pattern examples/pattern.json`, and print the `.txt` file of the same name. Each of them exits with status 0.

The `*_collection.json` files, `large_collection.json`, `large_set.json`, `borderline_set.json`, and the `verdicts/` folder hold further inputs and the recorded verdict envelopes that the test suite reads.
