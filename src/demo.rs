//! Temporary deterministic battles for exercising the UI before integration.

use crate::battle::{BattleEngine, BattleUpdate, PokemonView, Winner};

pub struct DemoEngine {
    roster: Vec<PokemonView>,
    active: Option<(usize, usize)>,
    turn: u16,
    player_hp: u16,
    opponent_hp: u16,
}

impl DemoEngine {
    pub fn new() -> Self {
        let roster = [
            ("Bulbasaur", "Grass/Poison", ["Vine Whip", "Tackle"]),
            ("Charmander", "Fire", ["Ember", "Scratch"]),
            ("Squirtle", "Water", ["Water Gun", "Tackle"]),
        ]
        .into_iter()
        .map(|(name, kind, moves)| PokemonView {
            name: name.into(),
            kind: kind.into(),
            hp: 30,
            max_hp: 30,
            moves: moves.into_iter().map(String::from).collect(),
        })
        .collect();
        Self {
            roster,
            active: None,
            turn: 0,
            player_hp: 0,
            opponent_hp: 0,
        }
    }

    fn snapshot(&self, index: usize, hp: u16) -> PokemonView {
        PokemonView {
            hp,
            ..self.roster[index].clone()
        }
    }

    fn update(
        &self,
        player: usize,
        opponent: usize,
        events: Vec<String>,
        winner: Option<Winner>,
    ) -> BattleUpdate {
        BattleUpdate {
            player: self.snapshot(player, self.player_hp),
            opponent: self.snapshot(opponent, self.opponent_hp),
            events,
            winner,
        }
    }
}

impl BattleEngine for DemoEngine {
    fn roster(&self) -> &[PokemonView] {
        &self.roster
    }

    fn start(&mut self, player: usize) -> Result<BattleUpdate, String> {
        let selected = self
            .roster
            .get(player)
            .ok_or("Choose a Pokémon from the roster.")?;
        let opponent = (player + 1) % self.roster.len();
        self.active = Some((player, opponent));
        self.turn = 0;
        self.player_hp = selected.max_hp;
        self.opponent_hp = self.roster[opponent].max_hp;
        let opening = format!("{} faces {}!", selected.name, self.roster[opponent].name);
        Ok(self.update(player, opponent, vec![opening], None))
    }

    fn play_turn(&mut self, move_index: usize) -> Result<BattleUpdate, String> {
        let (player, opponent) = self.active.ok_or("Select a Pokémon to start a match.")?;
        let pokemon = &self.roster[player];
        let action = pokemon
            .moves
            .get(move_index)
            .ok_or("Choose a listed move.")?;
        let foe = &self.roster[opponent];
        // Fixed preview damage lets testers reach either result by choosing different moves.
        let damage = self.opponent_hp.min(if move_index == 0 { 12 } else { 6 });
        self.opponent_hp -= damage;
        self.turn += 1;
        let mut events = vec![format!(
            "Turn {} • {} used {action} for {damage} damage.",
            self.turn, pokemon.name
        )];
        let winner = if self.opponent_hp == 0 {
            Some(Winner::Player)
        } else {
            let damage = self.player_hp.min(10);
            self.player_hp -= damage;
            events.push(format!(
                "{} used {} for {damage} damage.",
                foe.name, foe.moves[0]
            ));
            (self.player_hp == 0).then_some(Winner::Opponent)
        };
        if winner.is_some() {
            self.active = None;
        }
        Ok(self.update(player, opponent, events, winner))
    }
}
