# verifiers

`verifiers` is a terminal UI for running a worker/verifier loop with Claude CLI. You write one worker prompt and one or more verifier prompts. The app asks a worker to do the task, then runs each enabled verifier against the same shared file until every verifier passes or the run hits the iteration limit.

## What It Does

- Runs a worker and multiple verifiers in a visible feedback loop
- Shows verifier status, logs, and the shared working file in real time
- Persists your verifier list between runs
- Stores prompt history so you can reuse earlier tasks
- Lets you enable or disable verifiers without deleting them

## Requirements

- [Claude CLI](https://docs.anthropic.com/en/docs/claude-cli) installed and authenticated
- A working `claude` command on your `PATH`
- macOS or Linux for the published release binaries

## Installation

### From GitHub Releases

Download the latest release for your platform from the [Releases page](../../releases).

**macOS (Apple Silicon)**

```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-darwin-arm64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**macOS (Intel)**

```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-darwin-amd64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**Linux (x86_64)**

```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-linux-amd64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**Linux (ARM64)**

```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-linux-arm64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

### From Source

```bash
git clone https://github.com/bobrenjc93/verifiers.git
cd verifiers
cargo install --path .
```

## Quick Start

Launch the app:

```bash
verifiers
```

Then:

1. Enter the main prompt in the **Prompt** field.
2. Tab to **Verifier Prompt**, write a verifier, and press `Enter` to add it.
3. Repeat until you have the checks you want.
4. Tab to the verifier list if you want to disable any verifier with `Space`.
5. Press `Ctrl+S` to start the loop.

Example verifier prompts:

- `Confirm the implementation matches the requested behavior.`
- `Check that the output is concise and free of obvious mistakes.`
- `Verify the final result updates the README and keeps instructions accurate.`

## How The Loop Works

When you start a run, `verifiers` creates a temporary file at `/tmp/<uuid>.txt` with:

- One checkbox line per enabled verifier
- A blank line
- Your main prompt

From there:

1. The worker reads the file, does the requested work, and appends a `=== worker ===` section.
2. Each verifier reads the same file and evaluates the worker output against its own prompt.
3. A passing verifier marks only its own checkbox as checked.
4. A failing verifier leaves its checkbox unchecked and appends feedback describing what needs to change.
5. If any verifier fails, the app clears all checkboxes and starts another iteration.

The loop stops when all enabled verifiers pass or after 10 iterations.

## Controls

### Setup Screen

| Key                               | Action                                                  |
| --------------------------------- | ------------------------------------------------------- |
| `Tab` / `Shift+Tab`               | Move between prompt, verifier prompt, and verifier list |
| `Enter` in **Prompt**             | Insert a newline                                        |
| `Enter` in **Verifier Prompt**    | Add the verifier to the list                            |
| `Up` / `Down` in text inputs      | Scroll the focused input                                |
| `Up` / `Down` in verifier list    | Move selection                                          |
| `Space` in verifier list          | Enable or disable the selected verifier                 |
| `Ctrl+D` in verifier list         | Remove the selected verifier                            |
| `Ctrl+P` / `Ctrl+N` in **Prompt** | Browse saved prompt history                             |
| `Ctrl+S`                          | Start the run                                           |
| `Ctrl+C` / `Ctrl+Q`               | Quit                                                    |

### Running Screen

| Key                 | Action                                  |
| ------------------- | --------------------------------------- |
| `Tab` / `Shift+Tab` | Switch focus between log and file panes |
| `Up` / `Down`       | Scroll the focused pane                 |
| `q`                 | Quit                                    |

### Done Screen

When all verifiers pass, the running screen stays open and adds:

| Key      | Action                                            |
| -------- | ------------------------------------------------- |
| `Ctrl+E` | Return to setup with the current prompt preserved |
| `Ctrl+N` | Start a fresh run with a cleared prompt           |
| `q`      | Quit                                              |

## Persistence

`verifiers` stores state under your platform config directory in a `verifiers` folder:

- `verifiers.json`: saved verifier prompts and enabled/disabled state
- `prompt_history.json`: up to 50 recent prompts, deduplicated

On Linux this is typically under `$XDG_CONFIG_HOME/verifiers` or `~/.config/verifiers`.

## Development

```bash
cargo check
cargo clippy -- -D warnings
cargo test
```

## Troubleshooting

- If the run fails immediately, confirm `claude` is installed, authenticated, and available on `PATH`.
- If a verifier keeps failing, inspect the shared file and the appended verifier feedback in the file pane.
- If the loop reaches the maximum iteration count, tighten the worker prompt or make verifier prompts more specific.
