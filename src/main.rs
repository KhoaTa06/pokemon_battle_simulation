mod battle;
mod demo;
mod ui;
#[allow(dead_code)]
mod pokemon;

use std::io::{self, IsTerminal};

fn main() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "Run the battle preview in an interactive terminal.",
        ));
    }
    let mut terminal = ratatui::init();
    let result = ui::run(&mut terminal, &mut demo::DemoEngine::new());
    ratatui::restore();
    result
}
