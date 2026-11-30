# Recording the terminal demo

The animation at [media/money-shot.gif](media/money-shot.gif) is rendered from [media/demo.cast](media/demo.cast), a recording of [media/demo-session.sh](media/demo-session.sh) running the stickler binary over the files under examples. Every review and reading in it was printed by stickler during the recording. The script adds the typed prompts, and the exit lines come from an `echo` after each check. Nothing in it is drawn by hand.

The session runs three commands.

| Command | What it shows |
| --- | --- |
| `stickler check examples/smelly.diff` | A diff sent back with two objections, and exit status 1 |
| `stickler check examples/clean.diff` | A diff accepted with no objections, and exit status 0 |
| `stickler contested examples/contested.json` | The contested reading over three recorded verdict sets |

## Tools

The current capture was made with asciinema `3.2.0` and agg `1.8.1`. Install both with your package manager, for example `brew install asciinema agg` on macOS.

## Record and render

Run these commands from the root of a clone. The session runs under `env -i` with a minimal PATH, so the recording carries no prompt, user name, or path from the machine that made it.

```sh
cargo build --release --bin stickler
TERM=xterm-256color asciinema rec --headless --overwrite --window-size 120x26 --capture-env TERM --idle-time-limit 4 --title "stickler demo" -c 'env -i TERM=xterm-256color PATH="$PWD/target/release:/usr/bin:/bin" bash docs/media/demo-session.sh' docs/media/demo.cast
agg --quiet --theme github-dark --font-size 14 --last-frame-duration 4 docs/media/demo.cast docs/media/money-shot.gif
```

To watch the recording in a terminal instead of as a GIF, play the cast file.

```sh
asciinema play docs/media/demo.cast
```

## Changing the demo

Edit the `run` lines at the end of [media/demo-session.sh](media/demo-session.sh), then record and render again. Commit the script, the cast file, and the GIF together so the three always describe the same session.
