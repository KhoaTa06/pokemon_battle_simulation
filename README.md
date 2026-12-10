# Pokémon Battle Simulator

Khoa’s Rust terminal interface includes Pokémon selection, move selection, HP bars, a battle log, and a result screen. Zachary’s battle engine now supplies the combat state and rules behind that interface. Jim's opponent AI helps determine which move the opponent will use during their turn.

## Run the game

With stable Rust and Cargo installed, run `cargo run --locked` in a terminal. Type an option number and press Enter. Use ↑ and ↓ to review the battle log, choose 1 after a match to play again, or press Q to quit.

The original `DemoEngine` remains in `src/demo.rs` as a UI preview, while `main.rs` runs the real `CombatEngine`.

## Battle engine

`src/engine.rs` owns typed Pokémon, moves, current HP, match state, and turn resolution. It implements Khoa's existing `BattleEngine` boundary, so each UI action receives fresh display snapshots, only the new log messages, and an optional winner.

Damage uses a deterministic simplified Pokémon formula:

`base = (((2 × level / 5 + 2) × power × attack / defense) / 50) + 2`

Physical moves use Attack and Defense. Special moves use Special Attack and Special Defense. The base is multiplied by a 1.5 same-type attack bonus (STAB) when the move matches the attacker's type, and by the complete modern type chart. One or two defending types are supported, including immunity, 0.25× resistance, and 4× weakness. Integer arithmetic rounds down predictably. Zero defense is treated as one, non-immune damaging moves deal at least one HP, and HP is clamped at zero.

The faster Pokémon attacks first. Equal speed is deliberately player-first so tests and demonstrations are repeatable. A fainted Pokémon never retaliates, and input is validated before state changes.

Run the engine tests with:

```text
cargo test --locked
```

### Team integration and current limitations

The engine loads Kevin's roster from `src/pokemon.rs` and uses its Pokémon, moves, stats, and HP methods. Opponent move selection is isolated in `choose_opponent_move()` implemented by Jim, which determines which move the opponent will use based on the move's power and accuracy and the opponent's type resistance. Damage remains deterministic. Accuracy, status effects, critical hits, switching, and multi-Pokémon teams are not modeled.

## UI contract

The proposed `BattleEngine` trait in `src/battle.rs` defines the handoff. Expose the roster in menu order, accept a zero-based Pokémon index in `start`, and accept a zero-based move index in `play_turn`. Each successful action returns both Pokémon’s display stats, newly generated log messages, and an optional winner. Errors appear in the command area and leave the current screen open.

Construct the integrated engine in `src/main.rs` and pass it to `ui::run` in place of `DemoEngine`. The engine owns HP changes, move resolution, and opponent decisions.
