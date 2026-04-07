use crate::file_manager::FileManager;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn default_true() -> bool {
    true
}

fn insert_text(input: &mut String, cursor: &mut usize, text: &str) {
    input.insert_str(*cursor, text);
    *cursor += text.len();
}

fn normalize_pasted_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// A verifier definition: a prompt that tells Claude how to verify.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Verifier {
    pub prompt: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Verifier {
    pub fn label(index: usize) -> String {
        format!("Verifier {}", index + 1)
    }
}

/// Status of each verifier during a run.
#[derive(Clone, Debug, PartialEq)]
pub enum VerifierStatus {
    Pending,
    Running,
    Passed,
    Failed,
}

/// Messages sent from the runner task to the TUI.
#[derive(Clone, Debug)]
pub enum RunnerMessage {
    Log(String),
    VerifierStatusUpdate {
        index: usize,
        status: VerifierStatus,
    },
    IterationStart(u32),
    FileUpdated,
    Done,
    Error(String),
}

/// Which screen are we on?
#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Setup,
    Running,
    Done,
}

/// Which field is focused on the setup screen.
#[derive(Clone, Debug, PartialEq)]
pub enum SetupFocus {
    Prompt,
    VerifierPrompt,
    VerifierList,
}

/// The full application state.
pub struct App {
    pub screen: Screen,

    // Setup state
    pub prompt_input: String,
    pub prompt_cursor: usize,
    pub prompt_scroll: u16,
    pub verifier_prompt_input: String,
    pub verifier_prompt_cursor: usize,
    pub verifier_prompt_scroll: u16,
    pub verifiers: Vec<Verifier>,
    pub setup_focus: SetupFocus,
    pub selected_verifier: usize,

    // Prompt history
    pub prompt_history: Vec<String>,
    pub history_index: Option<usize>,
    pub history_draft: String,

    // Running state
    pub verifier_statuses: Vec<(String, VerifierStatus)>,
    pub logs: Vec<String>,
    pub file_contents: String,
    pub iteration: u32,
    pub file_manager: Option<FileManager>,
    pub log_scroll: u16,
    pub file_scroll: u16,
    pub scroll_focus: ScrollFocus,

    pub should_quit: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScrollFocus {
    Log,
    File,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Setup,
            prompt_input: String::new(),
            prompt_cursor: 0,
            prompt_scroll: 0,
            verifier_prompt_input: String::new(),
            verifier_prompt_cursor: 0,
            verifier_prompt_scroll: 0,
            verifiers: Vec::new(),
            setup_focus: SetupFocus::Prompt,
            selected_verifier: 0,
            prompt_history: Vec::new(),
            history_index: None,
            history_draft: String::new(),
            verifier_statuses: Vec::new(),
            logs: Vec::new(),
            file_contents: String::new(),
            iteration: 0,
            file_manager: None,
            log_scroll: 0,
            file_scroll: 0,
            scroll_focus: ScrollFocus::Log,
            should_quit: false,
        }
    }

    pub fn add_verifier(&mut self) {
        let prompt = self.verifier_prompt_input.trim().to_string();
        if !prompt.is_empty() {
            self.verifiers.push(Verifier {
                prompt,
                enabled: true,
            });
            self.verifier_prompt_input.clear();
            self.verifier_prompt_cursor = 0;
            self.verifier_prompt_scroll = 0;
            self.setup_focus = SetupFocus::VerifierPrompt;
        }
    }

    pub fn insert_char_into_focused_input(&mut self, c: char) {
        match self.setup_focus {
            SetupFocus::Prompt => {
                insert_text(
                    &mut self.prompt_input,
                    &mut self.prompt_cursor,
                    &c.to_string(),
                );
                self.history_index = None;
            }
            SetupFocus::VerifierPrompt => {
                insert_text(
                    &mut self.verifier_prompt_input,
                    &mut self.verifier_prompt_cursor,
                    &c.to_string(),
                );
            }
            SetupFocus::VerifierList => {}
        }
        self.scroll_focused_input_to_end();
    }

    pub fn insert_prompt_newline(&mut self) {
        insert_text(&mut self.prompt_input, &mut self.prompt_cursor, "\n");
        self.history_index = None;
        self.scroll_focused_input_to_end();
    }

    pub fn paste_into_focused_input(&mut self, text: &str) {
        match self.setup_focus {
            SetupFocus::Prompt => {
                let text = normalize_pasted_text(text);
                insert_text(&mut self.prompt_input, &mut self.prompt_cursor, &text);
                self.history_index = None;
            }
            SetupFocus::VerifierPrompt => {
                let text = normalize_pasted_text(text);
                insert_text(
                    &mut self.verifier_prompt_input,
                    &mut self.verifier_prompt_cursor,
                    &text,
                );
            }
            SetupFocus::VerifierList => {}
        }
        self.scroll_focused_input_to_end();
    }

    fn focused_setup_scroll_mut(&mut self) -> Option<&mut u16> {
        match self.setup_focus {
            SetupFocus::Prompt => Some(&mut self.prompt_scroll),
            SetupFocus::VerifierPrompt => Some(&mut self.verifier_prompt_scroll),
            SetupFocus::VerifierList => None,
        }
    }

    pub fn scroll_focused_input_up(&mut self) {
        if let Some(scroll) = self.focused_setup_scroll_mut() {
            *scroll = scroll.saturating_sub(1);
        }
    }

    pub fn scroll_focused_input_down(&mut self) {
        if let Some(scroll) = self.focused_setup_scroll_mut() {
            *scroll = scroll.saturating_add(1);
        }
    }

    pub fn scroll_focused_input_to_end(&mut self) {
        if let Some(scroll) = self.focused_setup_scroll_mut() {
            *scroll = u16::MAX;
        }
    }

    pub fn remove_selected_verifier(&mut self) {
        if !self.verifiers.is_empty() {
            self.verifiers.remove(self.selected_verifier);
            if self.selected_verifier >= self.verifiers.len() && self.selected_verifier > 0 {
                self.selected_verifier -= 1;
            }
        }
    }

    pub fn toggle_selected_verifier(&mut self) {
        if let Some(v) = self.verifiers.get_mut(self.selected_verifier) {
            v.enabled = !v.enabled;
        }
    }

    pub fn can_start(&self) -> bool {
        !self.prompt_input.trim().is_empty() && self.verifiers.iter().any(|v| v.enabled)
    }

    pub fn start_running(&mut self, file_manager: FileManager) {
        self.screen = Screen::Running;
        self.file_manager = Some(file_manager);
        self.verifier_statuses = self
            .verifiers
            .iter()
            .filter(|v| v.enabled)
            .enumerate()
            .map(|(index, _)| (Verifier::label(index), VerifierStatus::Pending))
            .collect();
    }

    pub fn edit_and_rerun(&mut self) {
        self.screen = Screen::Setup;
        self.setup_focus = SetupFocus::Prompt;
        self.prompt_cursor = self.prompt_input.len();
        self.prompt_scroll = u16::MAX;
        self.verifier_prompt_input.clear();
        self.verifier_prompt_cursor = 0;
        self.verifier_prompt_scroll = 0;
        self.history_index = None;
        self.history_draft.clear();
        self.verifier_statuses.clear();
        self.logs.clear();
        self.file_contents.clear();
        self.iteration = 0;
        self.file_manager = None;
        self.log_scroll = 0;
        self.file_scroll = 0;
        self.scroll_focus = ScrollFocus::Log;
    }

    pub fn reset_for_new_run(&mut self) {
        self.screen = Screen::Setup;
        self.prompt_input.clear();
        self.prompt_cursor = 0;
        self.prompt_scroll = 0;
        self.verifier_prompt_input.clear();
        self.verifier_prompt_cursor = 0;
        self.verifier_prompt_scroll = 0;
        self.setup_focus = SetupFocus::Prompt;
        self.history_index = None;
        self.history_draft.clear();
        self.verifier_statuses.clear();
        self.logs.clear();
        self.file_contents.clear();
        self.iteration = 0;
        self.file_manager = None;
        self.log_scroll = 0;
        self.file_scroll = 0;
        self.scroll_focus = ScrollFocus::Log;
    }

    pub fn handle_runner_message(&mut self, msg: RunnerMessage) {
        match msg {
            RunnerMessage::Log(text) => {
                self.logs.push(text);
                // Auto-scroll to bottom
                let total = self.logs.len() as u16;
                if total > 10 {
                    self.log_scroll = total - 10;
                }
            }
            RunnerMessage::VerifierStatusUpdate { index, status } => {
                if let Some(vs) = self.verifier_statuses.get_mut(index) {
                    vs.1 = status;
                }
            }
            RunnerMessage::IterationStart(n) => {
                self.iteration = n;
                // Reset all verifier statuses to Pending
                for vs in &mut self.verifier_statuses {
                    vs.1 = VerifierStatus::Pending;
                }
            }
            RunnerMessage::FileUpdated => {
                if let Some(fm) = &self.file_manager {
                    if let Ok(contents) = fm.read_contents() {
                        self.file_contents = contents;
                    }
                }
            }
            RunnerMessage::Done => {
                self.screen = Screen::Done;
                self.logs.push("All verifiers passed!".to_string());
            }
            RunnerMessage::Error(e) => {
                self.logs.push(format!("ERROR: {}", e));
            }
        }
    }
}

fn verifiers_path() -> PathBuf {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("verifiers");
    config_dir.join("verifiers.json")
}

pub fn save_verifiers(verifiers: &[Verifier]) {
    let path = verifiers_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(verifiers) {
        let _ = std::fs::write(&path, json);
    }
}

pub fn load_verifiers() -> Vec<Verifier> {
    let path = verifiers_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_default()
}

const MAX_PROMPT_HISTORY: usize = 50;

fn prompt_history_path() -> PathBuf {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("verifiers");
    config_dir.join("prompt_history.json")
}

pub fn save_prompt_history(history: &[String]) {
    let path = prompt_history_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(history) {
        let _ = std::fs::write(&path, json);
    }
}

pub fn load_prompt_history() -> Vec<String> {
    let path = prompt_history_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_default()
}

/// Add a prompt to history, deduplicating and capping at MAX_PROMPT_HISTORY.
pub fn add_to_prompt_history(history: &mut Vec<String>, prompt: &str) {
    let trimmed = prompt.trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    // Remove duplicate if it exists
    history.retain(|p| p != &trimmed);
    history.push(trimmed);
    // Cap at max
    if history.len() > MAX_PROMPT_HISTORY {
        let excess = history.len() - MAX_PROMPT_HISTORY;
        history.drain(..excess);
    }
}

#[cfg(test)]
mod tests {
    use super::{App, SetupFocus, Verifier};

    #[test]
    fn multiline_paste_stays_in_verifier_prompt() {
        let mut app = App::new();
        app.setup_focus = SetupFocus::VerifierPrompt;

        app.paste_into_focused_input("first line\r\nsecond line\nthird line");

        assert_eq!(
            app.verifier_prompt_input,
            "first line\nsecond line\nthird line"
        );
        assert_eq!(app.verifier_prompt_cursor, app.verifier_prompt_input.len());
        assert_eq!(app.verifier_prompt_scroll, u16::MAX);
    }

    #[test]
    fn add_verifier_resets_setup_input_cursors() {
        let mut app = App::new();
        app.verifier_prompt_input = "Prompt".to_string();
        app.verifier_prompt_cursor = app.verifier_prompt_input.len();
        app.verifier_prompt_scroll = 7;

        app.add_verifier();

        assert_eq!(app.verifiers.len(), 1);
        assert!(app.verifier_prompt_input.is_empty());
        assert_eq!(app.verifier_prompt_cursor, 0);
        assert_eq!(app.verifier_prompt_scroll, 0);
        assert_eq!(app.setup_focus, SetupFocus::VerifierPrompt);
    }

    #[test]
    fn setup_text_scroll_moves_and_saturates() {
        let mut app = App::new();
        app.setup_focus = SetupFocus::Prompt;

        app.scroll_focused_input_down();
        app.scroll_focused_input_down();
        app.scroll_focused_input_up();
        app.scroll_focused_input_up();
        app.scroll_focused_input_up();

        assert_eq!(app.prompt_scroll, 0);
    }

    #[test]
    fn verifier_labels_are_generated_from_position() {
        assert_eq!(Verifier::label(0), "Verifier 1");
        assert_eq!(Verifier::label(2), "Verifier 3");
    }
}
