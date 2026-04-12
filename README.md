# verifiers

`verifiers` is a terminal UI for running a worker/verifier loop with Claude CLI. You provide one worker prompt and one or more verifier prompts. The worker writes to a shared file, each verifier checks the result against its own criteria, and failed verifiers leave feedback for the next retry.

The app is useful when you want a simple review loop around a single task: generate something, verify it against multiple checks, then retry until everything passes.

## What It Does

- Runs a worker/verifier loop from a TUI instead of shelling out manually
- Shows verifier status, logs, and the shared working file live while the loop runs
- Lets you keep verifiers saved between runs and enable or disable them per session
- Stores recent worker prompts so you can rerun or tweak past tasks quickly

## Prerequisites

- [Claude CLI](https://docs.anthropic.com/en/docs/claude-cli) installed and authenticated
- `claude` available on your `PATH`

The app currently runs Claude via:

```bash
claude --dangerously-skip-permissions -p -
```

## Installation

### From GitHub Releases

Download the latest release for your platform from the [Releases page](../../releases).

**macOS (Apple Silicon):**
```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-darwin-arm64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**macOS (Intel):**
```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-darwin-amd64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**Linux (x86_64):**
```bash
curl -L https://github.com/bobrenjc93/verifiers/releases/latest/download/verifiers-linux-amd64.tar.gz | tar xz
sudo mv verifiers /usr/local/bin/
```

**Linux (ARM64):**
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

For local development:

```bash
cargo run
```

## Quick Start

```bash
verifiers
```

1. Enter a worker prompt in the **Prompt** field.
2. Press `Tab` to move to **Verifier Prompt**.
3. Type a verification prompt and press `Enter` to add it.
4. Repeat until you have the verifier set you want.
5. Optional: `Tab` into the verifier list to enable, disable, or remove saved verifiers.
6. Press `Ctrl+S` to start the loop.

Example verifier prompts:

- Confirm the output satisfies the original request completely.
- Confirm the output is factually correct and internally consistent.
- Confirm the output is concise and free of spelling errors.

## How It Works

When you start a run, `verifiers` creates a shared temp file at `/tmp/<uuid>.txt` with one checkbox per enabled verifier plus your worker prompt.

The loop then works like this:

1. The worker reads the file and appends a `=== worker ===` section with its result.
2. Each verifier reads the same file in sequence.
3. A passing verifier checks its own checkbox.
4. A failing verifier leaves its checkbox unchecked and appends a `=== Verifier N ===` section explaining what needs to change.
5. If any verifier fails, all checked boxes are cleared and the worker retries using the accumulated feedback.

The loop currently stops when all enabled verifiers pass or after 10 iterations.

## Interface

### Setup Screen

- Multi-line worker prompt input
- Separate verifier prompt input for adding new verifiers
- Saved verifier list with per-verifier enable or disable state
- Prompt history for quickly revisiting recent tasks

### Running Screen

- Verifier status panel
- Live process log
- Live view of the shared working file

### Done Screen

- Keep the current prompt and verifier set, then edit and rerun
- Reset the prompt and start a fresh run

## Keybindings

| Key | Setup screen | Running screen | Done screen |
| --- | --- | --- | --- |
| `Tab` / `Shift+Tab` | Cycle prompt, verifier input, and verifier list focus | Switch log/file focus | Switch log/file focus |
| `Enter` | Newline in **Prompt** or add verifier from **Verifier Prompt** | — | — |
| `Up` / `Down` | Scroll focused text input, or move selection in verifier list | Scroll focused panel | Scroll focused panel |
| `Space` | Toggle selected verifier in verifier list | — | — |
| `Ctrl+S` | Start the loop | — | — |
| `Ctrl+D` | Remove selected verifier from verifier list | — | — |
| `Ctrl+P` / `Ctrl+N` | Browse saved prompt history while focused on **Prompt** | — | `Ctrl+N` starts a fresh prompt |
| `Ctrl+E` | — | — | Edit the current prompt and rerun |
| `Ctrl+C` / `Ctrl+Q` | Quit | — | — |
| `q` | — | Quit | Quit |

## Persistence

`verifiers` stores its saved state in your OS config directory under `verifiers/`:

- `verifiers.json` for saved verifier definitions
- `prompt_history.json` for recent worker prompts

Prompt history is deduplicated and capped at 50 entries.
