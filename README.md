# verifiers

`verifiers` is a terminal UI for running a worker/verifier loop with Claude CLI.
You give the worker one task prompt and give each verifier a separate acceptance
test. The app keeps retrying the worker until every enabled verifier passes or
the loop hits its retry limit.

## How It Works

1. `verifiers` creates a shared scratch file in `/tmp`.
2. A worker Claude session reads that file, does the task, and appends its
   output.
3. Each verifier Claude session reads the same file and either checks off its
   own box or appends failure feedback.
4. If any verifier fails, the app clears the checkboxes and starts another
   worker iteration.
5. The loop stops when all enabled verifiers pass or after 10 iterations.

This gives you a lightweight way to add structured review criteria to a single
Claude-driven task without hand-running the same checks over and over.

## Requirements

- [Claude CLI](https://docs.anthropic.com/en/docs/claude-cli) installed and
  authenticated
- `claude` available on your `PATH`
- Rust toolchain if you want to build from source

`verifiers` currently shells out to:

```bash
claude --dangerously-skip-permissions -p
```

It also writes temporary prompt and work files under `/tmp` while a run is in
progress.

## Installation

### Build From Source

```bash
git clone https://github.com/bobrenjc93/verifiers.git
cd verifiers
cargo install --path .
```

### Prebuilt Archives

Tagged releases are configured to publish tarballs for:

- macOS (Apple Silicon)
- macOS (Intel)
- Linux (`x86_64`)
- Linux (`arm64`)

When a tagged release is available, download the archive for your platform from
the [Releases page](../../releases), extract `verifiers`, and move it somewhere
on your `PATH`.

## Quick Start

Launch the TUI:

```bash
verifiers
```

Example task prompt:

```text
Write a concise release note for a CLI change that adds prompt history and
verifier toggles.
```

Example verifier prompts:

- `Confirm the note is under 120 words and uses bullet points.`
- `Confirm it mentions only user-visible behavior.`
- `Confirm the tone is factual and not promotional.`

Typical flow:

1. Enter the worker prompt in the **Prompt** field.
2. Tab to **Verifier Prompt**, enter a verifier, and press **Enter** to add it.
3. Repeat until you have the checks you want.
4. Press **Ctrl+S** to start the loop.
5. Watch the log panel and shared file update in real time.
6. If the run succeeds, use **Ctrl+E** to refine the same prompt or
   **Ctrl+N** to start a new one.

## Saved State

`verifiers` persists:

- the verifier list
- up to 50 recent worker prompts

These files live under your platform config directory in a `verifiers/`
subdirectory. For example, on Linux that is typically:

```text
~/.config/verifiers/verifiers.json
~/.config/verifiers/prompt_history.json
```

## Keybindings

### Setup Screen

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Cycle between prompt, verifier input, and verifier list |
| `Enter` | Add a verifier when the verifier input is focused |
| `Enter` | Insert a newline when the main prompt is focused |
| `Up` / `Down` | Scroll text inputs, or move selection in the verifier list |
| `Left` / `Right` | Move the cursor in the focused text input |
| `Space` | Toggle the selected verifier on or off |
| `Ctrl+D` | Remove the selected verifier |
| `Ctrl+P` / `Ctrl+N` | Browse saved prompt history |
| `Ctrl+S` | Start the worker/verifier loop |
| `Ctrl+C` | Quit |

### Running Screen

| Key | Action |
| --- | --- |
| `Tab` / `Shift+Tab` | Switch focus between the log and file panels |
| `Up` / `Down` | Scroll the focused panel |
| `q` | Quit |

### Done Screen

| Key | Action |
| --- | --- |
| `Ctrl+E` | Return to setup with the current prompt still filled in |
| `Ctrl+N` | Reset the UI for a brand-new prompt |
| `Tab` / `Shift+Tab` | Switch focus between the log and file panels |
| `Up` / `Down` | Scroll the focused panel |
| `q` | Quit |

## Notes

- Only enabled verifiers are included in a run.
- Verifiers operate sequentially against the same shared file.
- Logs include Claude stdout/stderr and periodic heartbeat messages while a
  worker or verifier is still running.
