// Crossterm reads keyboard events, Ratatui draws widgets, and io supplies error types.
use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Gauge, Paragraph},
    DefaultTerminal, Frame,
};

// These shared types connect the interface to the battle engine.
use crate::battle::{BattleEngine, BattleUpdate, PokemonView, Winner};

// An enum represents one active screen. Battle and Results carry their display data.
enum Screen {
    Selection,
    Battle(BattleUpdate),
    Results(BattleUpdate, Winner),
}

// This struct owns the UI's input and history, along with its current screen.
// history_offset counts how many recent log entries to skip when scrolling back.
struct App {
    screen: Screen,
    input: String,
    feedback: String,
    log: Vec<String>,
    history_offset: usize,
}

impl App {
    // An associated constructor returns a fresh selection screen with empty buffers.
    fn new() -> Self {
        Self {
            screen: Screen::Selection,
            input: String::new(),
            feedback: String::new(),
            log: Vec::new(),
            history_offset: 0,
        }
    }

    // Mutable borrowing allows this method to update the UI and engine.
    // impl BattleEngine accepts a concrete engine satisfying the trait's contract.
    fn submit(&mut self, engine: &mut impl BattleEngine) {
        // take moves the input String out, leaving an empty String behind.
        // Parsing produces Result<usize, _>, so invalid text can be handled explicitly.
        let choice = std::mem::take(&mut self.input).parse::<usize>();
        // Borrow the screen and match its variant to find the available menu size.
        let count = match &self.screen {
            Screen::Selection => engine.roster().len(),
            Screen::Battle(state) => state.player.moves.len(),
            Screen::Results(..) => 1,
        };
        // A match guard accepts only valid menu numbers. The fallback shows feedback
        // and returns before any action reaches the engine.
        let number = match choice {
            Ok(n) if (1..=count).contains(&n) => n,
            _ => {
                self.feedback = format!("Enter a number from 1 to {count}.");
                return;
            }
        };
        // Dispatch the command by screen, converting menu numbers to zero-based indices.
        // On Results, assigning a new App resets the interface for another selection.
        let response = match self.screen {
            Screen::Selection => engine.start(number - 1),
            Screen::Battle(_) => engine.play_turn(number - 1),
            Screen::Results(..) => {
                *self = Self::new();
                return;
            }
        };
        // Result matching separates a successful battle update from an engine error.
        match response {
            Ok(mut state) => {
                // append transfers the new event Strings into the UI's owned log.
                // Reset scrolling so the latest action appears immediately.
                self.log.append(&mut state.events);
                self.history_offset = 0;
                self.feedback.clear();
                // Option represents whether a winner exists. Move the updated state
                // into the corresponding screen variant.
                self.screen = match state.winner {
                    Some(winner) => Screen::Results(state, winner),
                    None => Screen::Battle(state),
                };
            }
            Err(message) => self.feedback = message,
        }
    }

    // Pattern matching maps key events to actions. false tells the event loop to quit.
    fn handle_key(&mut self, key: KeyEvent, engine: &mut impl BattleEngine) -> bool {
        match key.code {
            // Alternative patterns and a modifier guard support the exit shortcuts.
            KeyCode::Esc | KeyCode::Char('q' | 'Q') => return false,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return false,
            KeyCode::Enter => self.submit(engine),
            // Editing mutates the owned input String and clears old feedback.
            KeyCode::Backspace => {
                self.input.pop();
                self.feedback.clear();
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                self.input.push(c);
                self.feedback.clear();
            }
            // Clamp the history position. Saturating subtraction prevents usize underflow.
            KeyCode::Up => {
                self.history_offset =
                    (self.history_offset + 1).min(self.log.len().saturating_sub(1));
            }
            KeyCode::Down => self.history_offset = self.history_offset.saturating_sub(1),
            // Other text gets feedback, while unrelated keys are ignored.
            KeyCode::Char(_) => self.feedback = "Use a numbered command.".into(),
            _ => {}
        }
        true
    }

    // Borrow the roster as a slice. Rendering also updates the clamped history offset.
    fn draw(&mut self, frame: &mut Frame, roster: &[PokemonView]) {
        let area = frame.area();
        // Use a compact message when the terminal cannot fit the normal layout.
        if area.width < 56 || area.height < 18 {
            frame.render_widget(
                Paragraph::new("Resize to 56 × 18 or larger. Q quits."),
                area,
            );
            return;
        }
        // Array destructuring names the four regions returned by the layout.
        // The body expands while the header, command, and hint each take one row.
        let [header, body, command, hint] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(area);
        frame.render_widget(
            Paragraph::new("Pokémon Battle Simulator").bold().cyan(),
            header,
        );
        // Borrow the screen payload to draw it without moving it out of App.
        match &self.screen {
            Screen::Selection => {
                // Iterators borrow each Pokémon, enumerate adds menu indices,
                // and map plus collect builds the display lines.
                let rows = roster
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        Line::from(format!(
                            "{}. {}  ·  {}  ·  {} HP",
                            i + 1,
                            p.name,
                            p.kind,
                            p.max_hp
                        ))
                    })
                    .collect::<Vec<_>>();
                frame.render_widget(
                    Paragraph::new(rows).block(Block::bordered().title(" Choose your Pokémon ")),
                    body,
                );
            }
            // Reuse the match renderer, passing None during battle and Some on results.
            // Separate fields can be borrowed for reading and mutation at the same time.
            Screen::Battle(state) => draw_match(
                frame,
                body,
                state,
                None,
                &self.log,
                &mut self.history_offset,
            ),
            Screen::Results(state, winner) => draw_match(
                frame,
                body,
                state,
                Some(*winner),
                &self.log,
                &mut self.history_offset,
            ),
        }
        // Display the current input, then show either controls or an error message.
        frame.render_widget(
            Paragraph::new(format!("Command > {}", self.input)).bold(),
            command,
        );
        if self.feedback.is_empty() {
            let controls = match self.screen {
                Screen::Selection => "Number + Enter to choose   Q quit",
                _ => "Number + Enter to choose   ↑/↓ history   Q quit",
            };
            frame.render_widget(Paragraph::new(controls), hint);
        } else {
            frame.render_widget(Paragraph::new(self.feedback.as_str()).yellow(), hint);
        }
    }
}

// Draw a borrowed battle snapshot and log. Only the scroll offset needs mutation.
fn draw_match(
    frame: &mut Frame,
    area: Rect,
    state: &BattleUpdate,
    winner: Option<Winner>,
    log: &[String],
    history_offset: &mut usize,
) {
    // Matching Option chooses a move menu or replay menu. Tuple destructuring
    // binds the title and choices returned by the selected branch.
    let (title, choices) = match winner {
        Some(winner) => {
            let result = match winner {
                Winner::Player => format!("Victory! {} won.", state.player.name),
                Winner::Opponent => format!("Defeat. {} won.", state.opponent.name),
            };
            (result, vec!["1. Play again".to_string()])
        }
        None => (
            "Choose a move".into(),
            state
                .player
                .moves
                .iter()
                .enumerate()
                .map(|(i, name)| format!("{}. {name}", i + 1))
                .collect(),
        ),
    };
    // Reserve space for health and actions, then give the remaining rows to history.
    let [health, actions, history] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(choices.len() as u16 + 2),
        Constraint::Min(3),
    ])
    .areas(area);
    // Split the health region equally and render each Pokémon through a shared helper.
    let [left, right] = Layout::horizontal([Constraint::Ratio(1, 2); 2]).areas(health);
    draw_hp(frame, left, "You", &state.player, Color::Green);
    draw_hp(frame, right, "Opponent", &state.opponent, Color::Cyan);
    frame.render_widget(
        Paragraph::new(choices.join("\n")).block(Block::bordered().title(format!(" {title} "))),
        actions,
    );

    // Subtract the border rows, clamp scrolling, and select a valid slice of the log.
    // Dereferencing history_offset updates the App field through its mutable reference.
    let visible = history.height.saturating_sub(2) as usize;
    *history_offset = (*history_offset).min(log.len().saturating_sub(visible));
    let end = log.len() - *history_offset;
    let start = end.saturating_sub(visible);
    // Borrow the visible messages as string slices to build the history widget.
    let lines = log[start..end]
        .iter()
        .map(|s| Line::from(s.as_str()))
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Battle log ")),
        history,
    );
}

// Shared references let the renderer read Pokémon data without owning or changing it.
fn draw_hp(frame: &mut Frame, area: Rect, side: &str, p: &PokemonView, color: Color) {
    // Convert HP to a floating-point fraction in [0, 1], avoiding division by zero.
    let ratio = f64::from(p.hp.min(p.max_hp)) / f64::from(p.max_hp.max(1));
    // Builder-style method chaining configures the label, color, and filled fraction.
    let gauge = Gauge::default()
        .block(Block::bordered().title(format!(" {side} · {} ", p.name)))
        .gauge_style(Style::default().fg(color))
        .label(format!("{} / {} HP", p.hp, p.max_hp))
        .ratio(ratio);
    frame.render_widget(gauge, area);
}

// The event loop borrows the terminal and engine for the duration of the interface.
// io::Result<()> reports terminal errors to the caller.
pub fn run(terminal: &mut DefaultTerminal, engine: &mut impl BattleEngine) -> io::Result<()> {
    let mut app = App::new();
    loop {
        // The closure borrows App for drawing. ? returns early if terminal drawing fails.
        terminal.draw(|frame| app.draw(frame, engine.roster()))?;
        // if let handles keyboard events while resize and other events trigger a redraw.
        // Only key presses run commands, avoiding duplicate actions from release events.
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press && !app.handle_key(key, engine) {
                return Ok(());
            }
        }
    }
}
