# verifiers

`verifiers` is a terminal UI for running a worker/verifier loop with the Claude CLI.

You give the app one worker prompt and one or more verifier prompts. It creates a shared work file, asks a worker agent to act on it, then runs verifier agents against the result. If any enabled verifier fails, the worker retries until all verifiers pass or the run hits the iteration limit.

## What It Does

Each run follows the same flow:

1. Create a temporary work file in `/tmp`.
2. Write one checkbox line per enabled verifier plus your prompt.
3. Ask a worker agent to read that file and append its work.
4. Run each verifier against the same file.
5. Retry until every verifier passes or 10 iterations have been attempted.

The UI keeps the verifier checklist, process logs, and live file contents visible while the run is in progress.

## Prerequisites

- [Claude CLI](https://docs.anthropic.com/en/docs/claude-cli) installed and authenticated
- `claude` available on your `PATH`
- Rust toolchain, only if you want to build from source

## Installation

### Prebuilt Releases

Release artifacts are published from Git tags. If the [Releases page](https://github.com/bobrenjc93/verifiers/releases) is empty, install from source instead.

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

### Install With Cargo

```bash
cargo install --git https://github.com/bobrenjc93/verifiers verifiers
```

### Build From a Local Checkout

```bash
git clone https://github.com/bobrenjc93/verifiers.git
cd verifiers
cargo install --path .
```

## Quick Start

```bash
verifiers
```

1. Enter the main task in the **Prompt** field.
2. Move to **Verifier Prompt**, enter a verification rule, and press `Enter` to add it.
3. Add as many verifiers as you need.
4. Optionally tab to the verifier list to disable or remove saved verifiers.
5. Press `Ctrl+S` to start the run.

### Example

**Prompt**

```text
Implement a small CLI that reads a JSON file and prints a summary.
Add tests for the happy path and one invalid-input case.
```

**Verifier Prompt**

```text
Fail unless the requested CLI behavior exists, the code is readable, and tests cover both the success case and an invalid input case.
```

## Screens

### Setup Screen

Use the setup screen to compose the worker prompt, add verifier prompts, and manage the saved verifier list.

### Running Screen

The running view shows:

- current iteration number
- pass/fail status for each enabled verifier
- live process logs from worker and verifier agents
- the temporary shared file being updated between iterations

When all verifiers pass, the run moves to a done state where you can edit the existing prompt or start over with a new one.

## Keybindings

### Setup Screen

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Move between prompt, verifier input, and verifier list |
| `Enter` | Insert a newline in **Prompt** or add the current verifier from **Verifier Prompt** |
| `Up` / `Down` | Scroll the focused text input, or move selection in the verifier list |
| `Space` | Toggle the selected verifier on or off |
| `Ctrl+D` | Remove the selected verifier |
| `Ctrl+P` / `Ctrl+N` | Browse prompt history while focused on **Prompt** |
| `Ctrl+S` | Start a run |
| `Ctrl+C` / `Ctrl+Q` | Quit |

### Running Screen

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Switch focus between the log and file panels |
| `Up` / `Down` | Scroll the focused panel |
| `q` | Quit |

### Done Screen

| Key | Action |
| --- | --- |
| `Ctrl+E` | Return to setup with the current prompt loaded |
| `Ctrl+N` | Start over with a new prompt |
| `q` | Quit |

## Saved State

`verifiers` persists verifier prompts and prompt history in your platform config directory.

- Verifiers: `verifiers/verifiers.json`
- Prompt history: `verifiers/prompt_history.json`

On Linux this is typically under `~/.config/verifiers/`.

## Notes

- Only enabled verifiers are included in a run.
- The shared work file is created under `/tmp` and updated in place during each iteration.
- The runner currently shells out to `claude --dangerously-skip-permissions -p -`.
