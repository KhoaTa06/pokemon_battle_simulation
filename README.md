# Pokémon Battle Simulator

Khoa’s Rust terminal interface includes Pokémon selection, move selection, HP bars, a battle log, and a result screen. It runs against a small sample roster while the team develops the battle engine.

## Run the preview

With stable Rust and Cargo installed, run `cargo run --locked` in a terminal. Type an option number and press Enter. Use ↑ and ↓ to review the battle log, choose 1 after a match to play again, or press Q to quit.

To try both outcomes, choose any starter and use its first move three times for a win. In a fresh match, use its second move three times for a loss. The preview uses fixed damage.

## Connect the battle engine

The proposed `BattleEngine` trait in `src/battle.rs` defines the handoff. Expose the roster in menu order, accept a zero-based Pokémon index in `start`, and accept a zero-based move index in `play_turn`. Each successful action returns both Pokémon’s display stats, newly generated log messages, and an optional winner. Errors appear in the command area and leave the current screen open.

Construct the integrated engine in `src/main.rs` and pass it to `ui::run` in place of `DemoEngine`. The engine owns HP changes, move resolution, and opponent decisions.
