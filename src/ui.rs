use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Gauge, Paragraph},
    DefaultTerminal, Frame,
};

use crate::battle::{BattleEngine, BattleUpdate, PokemonView, Winner};

enum Screen {
    Selection,
    Battle(BattleUpdate),
    Results(BattleUpdate, Winner),
}

struct App {
    screen: Screen,
    input: String,
    feedback: String,
    log: Vec<String>,
    history_offset: usize,
}

impl App {
    fn new() -> Self {
        Self {
            screen: Screen::Selection,
            input: String::new(),
            feedback: String::new(),
            log: Vec::new(),
            history_offset: 0,
        }
    }

    fn submit(&mut self, engine: &mut impl BattleEngine) {
        let choice = std::mem::take(&mut self.input).parse::<usize>();
        let count = match &self.screen {
            Screen::Selection => engine.roster().len(),
            Screen::Battle(state) => state.player.moves.len(),
            Screen::Results(..) => 1,
        };
        let number = match choice {
            Ok(n) if (1..=count).contains(&n) => n,
            _ => {
                self.feedback = format!("Enter a number from 1 to {count}.");
                return;
            }
        };
        let response = match self.screen {
            Screen::Selection => engine.start(number - 1),
            Screen::Battle(_) => engine.play_turn(number - 1),
            Screen::Results(..) => {
                *self = Self::new();
                return;
            }
        };
        match response {
            Ok(mut state) => {
                self.log.append(&mut state.events);
                self.history_offset = 0;
                self.feedback.clear();
                self.screen = match state.winner {
                    Some(winner) => Screen::Results(state, winner),
                    None => Screen::Battle(state),
                };
            }
            Err(message) => self.feedback = message,
        }
    }

    fn handle_key(&mut self, key: KeyEvent, engine: &mut impl BattleEngine) -> bool {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'Q') => return false,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return false,
            KeyCode::Enter => self.submit(engine),
            KeyCode::Backspace => {
                self.input.pop();
                self.feedback.clear();
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                self.input.push(c);
                self.feedback.clear();
            }
            KeyCode::Up => {
                self.history_offset =
                    (self.history_offset + 1).min(self.log.len().saturating_sub(1));
            }
            KeyCode::Down => self.history_offset = self.history_offset.saturating_sub(1),
            KeyCode::Char(_) => self.feedback = "Use a numbered command.".into(),
            _ => {}
        }
        true
    }

    fn draw(&mut self, frame: &mut Frame, roster: &[PokemonView]) {
        let area = frame.area();
        if area.width < 56 || area.height < 18 {
            frame.render_widget(
                Paragraph::new("Resize to 56 × 18 or larger. Q quits."),
                area,
            );
            return;
        }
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
        match &self.screen {
            Screen::Selection => {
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

fn draw_match(
    frame: &mut Frame,
    area: Rect,
    state: &BattleUpdate,
    winner: Option<Winner>,
    log: &[String],
    history_offset: &mut usize,
) {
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
    let [health, actions, history] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(choices.len() as u16 + 2),
        Constraint::Min(3),
    ])
    .areas(area);
    let [left, right] = Layout::horizontal([Constraint::Ratio(1, 2); 2]).areas(health);
    draw_hp(frame, left, "You", &state.player, Color::Green);
    draw_hp(frame, right, "Opponent", &state.opponent, Color::Cyan);
    frame.render_widget(
        Paragraph::new(choices.join("\n")).block(Block::bordered().title(format!(" {title} "))),
        actions,
    );

    let visible = history.height.saturating_sub(2) as usize;
    *history_offset = (*history_offset).min(log.len().saturating_sub(visible));
    let end = log.len() - *history_offset;
    let start = end.saturating_sub(visible);
    let lines = log[start..end]
        .iter()
        .map(|s| Line::from(s.as_str()))
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Battle log ")),
        history,
    );
}

fn draw_hp(frame: &mut Frame, area: Rect, side: &str, p: &PokemonView, color: Color) {
    let ratio = f64::from(p.hp.min(p.max_hp)) / f64::from(p.max_hp.max(1));
    let gauge = Gauge::default()
        .block(Block::bordered().title(format!(" {side} · {} ", p.name)))
        .gauge_style(Style::default().fg(color))
        .label(format!("{} / {} HP", p.hp, p.max_hp))
        .ratio(ratio);
    frame.render_widget(gauge, area);
}

pub fn run(terminal: &mut DefaultTerminal, engine: &mut impl BattleEngine) -> io::Result<()> {
    let mut app = App::new();
    loop {
        terminal.draw(|frame| app.draw(frame, engine.roster()))?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press && !app.handle_key(key, engine) {
                return Ok(());
            }
        }
    }
}
