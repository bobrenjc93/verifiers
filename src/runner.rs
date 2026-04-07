use crate::app::{RunnerMessage, Verifier, VerifierStatus};
use crate::file_manager::FileManager;
use std::fs;
use std::process::Stdio;
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio::time::{self, Duration};
use uuid::Uuid;

/// Write a prompt string to a temp file and return the path.
fn write_prompt_file(prompt: &str) -> std::io::Result<String> {
    let path = format!("/tmp/verifiers_prompt_{}.txt", Uuid::new_v4());
    fs::write(&path, prompt)?;
    Ok(path)
}

/// Remove a temp prompt file (best effort).
fn cleanup_prompt_file(path: &str) {
    let _ = fs::remove_file(path);
}

fn send_log(tx: &mpsc::UnboundedSender<RunnerMessage>, message: impl Into<String>) {
    let _ = tx.send(RunnerMessage::Log(message.into()));
}

fn summarize_output(output: &str) -> String {
    let trimmed = output.trim();
    if trimmed.is_empty() {
        return "<empty>".to_string();
    }

    const MAX_LINES: usize = 12;
    const MAX_CHARS: usize = 1_200;

    let lines: Vec<&str> = trimmed.lines().collect();
    let start = lines.len().saturating_sub(MAX_LINES);
    let mut summary = lines[start..].join("\n");

    if summary.len() > MAX_CHARS {
        summary = format!("...{}", &summary[summary.len() - MAX_CHARS..]);
    }

    summary
}

async fn drain_stream<R>(
    reader: R,
    prefix: String,
    tx: mpsc::UnboundedSender<RunnerMessage>,
) -> Result<String, String>
where
    R: AsyncRead + Unpin,
{
    let mut reader = BufReader::new(reader);
    let mut collected = String::new();
    let mut buf = Vec::new();

    loop {
        buf.clear();
        let read = reader
            .read_until(b'\n', &mut buf)
            .await
            .map_err(|e| format!("Failed to read process output: {}", e))?;
        if read == 0 {
            break;
        }

        let chunk = String::from_utf8_lossy(&buf).to_string();
        collected.push_str(&chunk);

        let line = chunk.trim_end_matches(&['\r', '\n'][..]);
        if !line.is_empty() {
            send_log(&tx, format!("{} {}", prefix, line));
        }
    }

    Ok(collected)
}

/// Run `claude --dangerously-skip-permissions -p - < {prompt_file}` and return stdout.
async fn run_claude(
    role_label: &str,
    prompt: &str,
    tx: &mpsc::UnboundedSender<RunnerMessage>,
) -> Result<String, String> {
    let prompt_file =
        write_prompt_file(prompt).map_err(|e| format!("Failed to write prompt file: {}", e))?;
    send_log(
        tx,
        format!(
            "{}: wrote prompt file {} ({} bytes)",
            role_label,
            prompt_file,
            prompt.len()
        ),
    );

    let mut child = Command::new("bash")
        .arg("-c")
        .arg(format!(
            "exec claude --dangerously-skip-permissions -p - < '{}'",
            prompt_file
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            cleanup_prompt_file(&prompt_file);
            format!("Failed to spawn claude: {}", e)
        })?;

    let pid = child.id().unwrap_or(0);
    send_log(
        tx,
        format!(
            "{}: spawned claude pid {} using prompt file {}",
            role_label, pid, prompt_file
        ),
    );

    let stdout = child.stdout.take().ok_or_else(|| {
        cleanup_prompt_file(&prompt_file);
        "Failed to capture claude stdout".to_string()
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        cleanup_prompt_file(&prompt_file);
        "Failed to capture claude stderr".to_string()
    })?;

    let stdout_task = tokio::spawn(drain_stream(
        stdout,
        format!("{} stdout:", role_label),
        tx.clone(),
    ));
    let stderr_task = tokio::spawn(drain_stream(
        stderr,
        format!("{} stderr:", role_label),
        tx.clone(),
    ));

    let start = Instant::now();
    let mut heartbeat = time::interval(Duration::from_secs(10));
    heartbeat.tick().await;

    let status = loop {
        tokio::select! {
            result = child.wait() => {
                break result.map_err(|e| format!("Failed while waiting for claude pid {}: {}", pid, e))?;
            }
            _ = heartbeat.tick() => {
                send_log(
                    tx,
                    format!(
                        "{}: pid {} still running after {}s",
                        role_label,
                        pid,
                        start.elapsed().as_secs()
                    ),
                );
            }
        }
    };

    let stdout = stdout_task
        .await
        .map_err(|e| format!("Failed to join stdout task for pid {}: {}", pid, e))??;
    let stderr = stderr_task
        .await
        .map_err(|e| format!("Failed to join stderr task for pid {}: {}", pid, e))??;

    cleanup_prompt_file(&prompt_file);
    send_log(
        tx,
        format!(
            "{}: pid {} exited with {} after {}s",
            role_label,
            pid,
            status,
            start.elapsed().as_secs()
        ),
    );

    if status.success() {
        if stdout.trim().is_empty() && stderr.trim().is_empty() {
            send_log(
                tx,
                format!("{}: completed without emitted output", role_label),
            );
        }
        Ok(stdout)
    } else {
        Err(format!(
            "claude pid {} exited with {}: stdout={}, stderr={}",
            pid,
            status,
            summarize_output(&stdout),
            summarize_output(&stderr)
        ))
    }
}

/// Run the full worker/verifier loop.
pub async fn run_loop(
    file_manager: FileManager,
    _prompt: String,
    verifiers: Vec<Verifier>,
    tx: mpsc::UnboundedSender<RunnerMessage>,
) {
    let file_path = file_manager.path.display().to_string();
    let max_iterations = 10;

    for iteration in 1..=max_iterations {
        let _ = tx.send(RunnerMessage::IterationStart(iteration));
        let _ = tx.send(RunnerMessage::Log(format!(
            "--- Iteration {} ---",
            iteration
        )));

        // Step 1: Run the worker
        let _ = tx.send(RunnerMessage::Log("Starting worker...".to_string()));
        let worker_prompt = format!(
            "You are a worker agent. Read the file at {} and follow the instructions in it. \
             Do the work described by the prompt in the file. When you are done, append a section \
             to the file in this format:\n\n=== worker ===\n<describe what you did>\n\n\
             Important: Do NOT modify the checkbox lines at the top of the file. Only append your work section.",
            file_path
        );

        match run_claude("worker", &worker_prompt, &tx).await {
            Ok(_) => {
                send_log(&tx, "Worker complete.");
            }
            Err(e) => {
                let _ = tx.send(RunnerMessage::Error(format!("Worker failed: {}", e)));
                return;
            }
        }
        let _ = tx.send(RunnerMessage::FileUpdated);

        // Step 2: Run each verifier sequentially
        let mut all_passed = true;
        for (i, verifier) in verifiers.iter().enumerate() {
            let verifier_name = Verifier::label(i);
            let _ = tx.send(RunnerMessage::VerifierStatusUpdate {
                index: i,
                status: VerifierStatus::Running,
            });
            let _ = tx.send(RunnerMessage::Log(format!(
                "Running verifier: {}...",
                verifier_name
            )));

            let verifier_prompt = format!(
                "You are a verifier agent named '{}'. Read the file at {}.\n\n\
                 Your verification criteria: {}\n\n\
                 Instructions:\n\
                 1. Read the file and evaluate the worker's output against your criteria.\n\
                 2. If the work PASSES your verification:\n\
                    - Edit the file to change the line '[] {}' to '[x] {}'\n\
                 3. If the work FAILS your verification:\n\
                    - Do NOT check the checkbox (leave it as '[] {}')\n\
                    - Append a section to the file:\n\
                      === {} ===\n\
                      <explain why it failed and what needs to be fixed>\n\n\
                 Only modify YOUR checkbox line. Do not touch other verifiers' checkboxes.",
                verifier_name,
                file_path,
                verifier.prompt,
                verifier_name,
                verifier_name,
                verifier_name,
                verifier_name,
            );

            match run_claude(&verifier_name, &verifier_prompt, &tx).await {
                Ok(_) => {}
                Err(e) => {
                    let _ = tx.send(RunnerMessage::Error(format!(
                        "Verifier '{}' failed to run: {}",
                        verifier_name, e
                    )));
                    let _ = tx.send(RunnerMessage::VerifierStatusUpdate {
                        index: i,
                        status: VerifierStatus::Failed,
                    });
                    all_passed = false;
                    continue;
                }
            }

            let _ = tx.send(RunnerMessage::FileUpdated);

            // Check if this verifier's checkbox is checked
            match file_manager.parse_checkboxes() {
                Ok(checkboxes) => {
                    let passed = checkboxes
                        .iter()
                        .find(|(name, _)| name == &verifier_name)
                        .map(|(_, checked)| *checked)
                        .unwrap_or(false);

                    if passed {
                        let _ = tx.send(RunnerMessage::VerifierStatusUpdate {
                            index: i,
                            status: VerifierStatus::Passed,
                        });
                        let _ = tx.send(RunnerMessage::Log(format!("{}: PASSED", verifier_name)));
                    } else {
                        let _ = tx.send(RunnerMessage::VerifierStatusUpdate {
                            index: i,
                            status: VerifierStatus::Failed,
                        });
                        let _ = tx.send(RunnerMessage::Log(format!("{}: FAILED", verifier_name)));
                        all_passed = false;
                    }
                }
                Err(e) => {
                    let _ = tx.send(RunnerMessage::Error(format!(
                        "Failed to parse checkboxes: {}",
                        e
                    )));
                    all_passed = false;
                }
            }
        }

        // Step 3: Check results
        if all_passed {
            let _ = tx.send(RunnerMessage::FileUpdated);
            let _ = tx.send(RunnerMessage::Done);
            return;
        }

        // Not all passed — uncheck all boxes and retry
        let _ = tx.send(RunnerMessage::Log(
            "Not all verifiers passed. Unchecking all boxes and retrying...".to_string(),
        ));
        if let Err(e) = file_manager.uncheck_all() {
            let _ = tx.send(RunnerMessage::Error(format!(
                "Failed to uncheck boxes: {}",
                e
            )));
            return;
        }
        let _ = tx.send(RunnerMessage::FileUpdated);
    }

    let _ = tx.send(RunnerMessage::Error(format!(
        "Reached maximum iterations ({}). Stopping.",
        max_iterations
    )));
}
