//! Proposed UI boundary. The engine owns combat state and supplies display snapshots.

#[derive(Clone)]
pub struct PokemonView {
    pub name: String,
    pub kind: String,
    pub hp: u16,
    pub max_hp: u16,
    pub moves: Vec<String>,
}

#[derive(Clone, Copy)]
pub enum Winner {
    Player,
    Opponent,
}

pub struct BattleUpdate {
    pub player: PokemonView,
    pub opponent: PokemonView,
    /// Only the new messages from this action, in battle order.
    pub events: Vec<String>,
    pub winner: Option<Winner>,
}

pub trait BattleEngine {
    fn roster(&self) -> &[PokemonView];
    /// Start a fresh match with the zero-based index into the displayed roster.
    fn start(&mut self, pokemon: usize) -> Result<BattleUpdate, String>;
    /// Resolve a whole turn using the zero-based index into the player's moves.
    fn play_turn(&mut self, move_index: usize) -> Result<BattleUpdate, String>;
}
