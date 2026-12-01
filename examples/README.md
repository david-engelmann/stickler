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

The remaining fifteen commands, `census`, `contested`, `pattern`, `borderline`, `outcomes`, `verdicts`, `shapes`, `choices`, `categories`, `grounds`, `judgements`, `standings`, `states`, `flags`, and `models`, each read the file named after the command, such as `stickler pattern examples/pattern.json`, and print the `.txt` file of the same name. Each of them exits with status 0.

The `*_collection.json` files, `large_collection.json`, `large_set.json`, `borderline_set.json`, and the `verdicts/` folder hold further inputs and the recorded verdict envelopes that the test suite reads.
