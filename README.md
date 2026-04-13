# verifiers

`verifiers` is a terminal UI that runs a worker/verifier loop on top of Claude CLI.

You describe the task once, add one or more verifier prompts, and let the app keep iterating until every verifier passes. The worker does the work, each verifier inspects the result independently, and failed checks send the worker back for another attempt.

## What It Does

- Runs a worker agent followed by a sequence of verifier agents
- Persists your verifier list between sessions
- Stores prompt history so you can reuse earlier tasks
- Shows live logs and the shared working file while Claude runs
- Lets you enable or disable individual verifiers before starting
- Supports edit-and-rerun or new-run flows after a successful pass

## How The Loop Works

When you start a run, `verifiers` creates a temporary shared file that contains:

1. One checkbox line per enabled verifier
2. Your original prompt
3. Any content the worker appends while doing the task
4. Any pass/fail notes appended by verifier agents

The runtime flow is:

1. The worker reads the shared file and performs the task.
2. Each verifier reads the same file and checks the worker output against its own prompt.
3. Passing verifiers mark their checkbox complete.
4. If any verifier fails, all checkboxes are reset and the worker starts another iteration.
5. The loop stops when all enabled verifiers pass.

The current implementation retries for up to 10 iterations.

## Requirements

- [Claude CLI](https://docs.anthropic.com/en/docs/claude-cli) installed and authenticated
- A terminal that can run a full-screen TUI
- Rust toolchain if you want to build from source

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

Run the app:

```bash
verifiers
```

Then:

1. Enter the main task prompt.
2. Tab to the verifier prompt field.
3. Enter a verifier instruction and press `Enter` to add it.
4. Repeat for as many verifiers as you want.
5. Press `Ctrl+S` to begin.

## Example Setup

**Worker prompt**

```text
Implement the requested change in this repository and keep the diff minimal.
```

**Verifier prompts**

- Confirm the implementation satisfies the request and does not leave obvious gaps.
- Confirm the change does not introduce unnecessary edits or unrelated refactors.
- Confirm tests or validation steps that should have been run are called out clearly.

The best verifier prompts are specific and independent. If every verifier is checking the same thing, the loop is weaker than it looks.

## Screens And Controls

### Setup Screen

Use this screen to define the worker prompt and manage verifiers.

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Move between prompt, verifier input, and verifier list |
| `Enter` | Add a verifier when focused on the verifier input |
| `Enter` | Insert a newline when focused on the main prompt |
| `Up` / `Down` | Scroll the focused text input |
| `Ctrl+P` / `Ctrl+N` | Browse saved prompt history while focused on the main prompt |
| `Space` | Enable or disable the selected verifier in the verifier list |
| `Ctrl+D` | Remove the selected verifier in the verifier list |
| `Ctrl+S` | Start the run |
| `Ctrl+C` / `Ctrl+Q` | Quit |

### Running Screen

This screen shows the current iteration, verifier states, log output, and the shared file contents.

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Switch focus between log and file panes |
| `Up` / `Down` | Scroll the focused pane |
| `q` | Quit |

### Done Screen

After all verifiers pass, you can either reuse the prompt or start fresh.

| Key | Action |
| --- | --- |
| `Ctrl+E` | Return to setup with the existing prompt preserved |
| `Ctrl+N` | Start a brand-new run with an empty prompt |
| `q` | Quit |

## Local Files

`verifiers` stores state in two places:

- Temporary shared run files under `/tmp`, named like `/tmp/<uuid>.txt`
- Persistent config files under your platform config directory in `verifiers/`

Typical persisted files:

- `verifiers.json`: saved verifier definitions, including enabled/disabled state
- `prompt_history.json`: up to 50 recent prompts

On Linux, these usually live under `~/.config/verifiers/`. Other platforms use the standard config directory reported by the OS.

## Notes

- Only enabled verifiers participate in a run.
- The worker and verifiers operate through Claude CLI, so your Claude authentication and local environment matter.
- The app shows the exact shared file it is using, which makes it easier to understand why a verifier passed or failed.
