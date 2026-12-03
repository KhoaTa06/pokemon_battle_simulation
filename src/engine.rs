//! Deterministic, simplified Pokémon battle mechanics.
//!
//! The data in this module is deliberately small and temporary.  Teammates can
//! replace [`starter_roster`] and [`choose_opponent_move`] without changing the
//! combat rules or the UI-facing [`BattleEngine`] implementation.

use crate::battle::{BattleEngine, BattleUpdate, PokemonView, Winner};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum PokemonType {
    Normal,
    Fire,
    Water,
    Electric,
    Grass,
    Ice,
    Fighting,
    Poison,
    Ground,
    Flying,
    Psychic,
    Bug,
    Rock,
    Ghost,
    Dragon,
    Dark,
    Steel,
    Fairy,
}

impl PokemonType {
    fn name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Fire => "Fire",
            Self::Water => "Water",
            Self::Electric => "Electric",
            Self::Grass => "Grass",
            Self::Ice => "Ice",
            Self::Fighting => "Fighting",
            Self::Poison => "Poison",
            Self::Ground => "Ground",
            Self::Flying => "Flying",
            Self::Psychic => "Psychic",
            Self::Bug => "Bug",
            Self::Rock => "Rock",
            Self::Ghost => "Ghost",
            Self::Dragon => "Dragon",
            Self::Dark => "Dark",
            Self::Steel => "Steel",
            Self::Fairy => "Fairy",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub name: String,
    pub move_type: PokemonType,
    pub power: u16,
}

impl Move {
    fn new(name: &str, move_type: PokemonType, power: u16) -> Self {
        Self {
            name: name.into(),
            move_type,
            power,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pokemon {
    pub name: String,
    pub level: u16,
    pub types: Vec<PokemonType>,
    pub max_hp: u16,
    pub hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
    pub moves: Vec<Move>,
}

impl Pokemon {
    #[allow(clippy::too_many_arguments)]
    fn new(
        name: &str,
        level: u16,
        types: Vec<PokemonType>,
        max_hp: u16,
        attack: u16,
        defense: u16,
        speed: u16,
        moves: Vec<Move>,
    ) -> Self {
        Self {
            name: name.into(),
            level,
            types,
            max_hp,
            hp: max_hp,
            attack,
            defense,
            speed,
            moves,
        }
    }

    fn view(&self) -> PokemonView {
        PokemonView {
            name: self.name.clone(),
            kind: self
                .types
                .iter()
                .map(|kind| kind.name())
                .collect::<Vec<_>>()
                .join("/"),
            hp: self.hp.min(self.max_hp),
            max_hp: self.max_hp,
            moves: self
                .moves
                .iter()
                .map(|action| action.name.clone())
                .collect(),
        }
    }
}

/// Returns one type's multiplier against one defending type.
pub fn type_effectiveness(attack: PokemonType, defense: PokemonType) -> f64 {
    use PokemonType::*;
    match (attack, defense) {
        (Normal, Ghost)
        | (Fighting, Ghost)
        | (Poison, Steel)
        | (Ground, Flying)
        | (Ghost, Normal)
        | (Electric, Ground)
        | (Psychic, Dark)
        | (Dragon, Fairy) => 0.0,

        (Fire, Grass | Ice | Bug | Steel)
        | (Water, Fire | Ground | Rock)
        | (Electric, Water | Flying)
        | (Grass, Water | Ground | Rock)
        | (Ice, Grass | Ground | Flying | Dragon)
        | (Fighting, Normal | Ice | Rock | Dark | Steel)
        | (Poison, Grass | Fairy)
        | (Ground, Fire | Electric | Poison | Rock | Steel)
        | (Flying, Grass | Fighting | Bug)
        | (Psychic, Fighting | Poison)
        | (Bug, Grass | Psychic | Dark)
        | (Rock, Fire | Ice | Flying | Bug)
        | (Ghost, Psychic | Ghost)
        | (Dragon, Dragon)
        | (Dark, Psychic | Ghost)
        | (Steel, Ice | Rock | Fairy)
        | (Fairy, Fighting | Dragon | Dark) => 2.0,

        (Normal, Rock | Steel)
        | (Fire, Fire | Water | Rock | Dragon)
        | (Water, Water | Grass | Dragon)
        | (Electric, Electric | Grass | Dragon)
        | (Grass, Fire | Grass | Poison | Flying | Bug | Dragon | Steel)
        | (Ice, Fire | Water | Ice | Steel)
        | (Fighting, Poison | Flying | Psychic | Bug | Fairy)
        | (Poison, Poison | Ground | Rock | Ghost)
        | (Ground, Grass | Bug)
        | (Flying, Electric | Rock | Steel)
        | (Psychic, Psychic | Steel)
        | (Bug, Fire | Fighting | Poison | Flying | Ghost | Steel | Fairy)
        | (Rock, Fighting | Ground | Steel)
        | (Ghost, Dark)
        | (Dragon, Steel)
        | (Dark, Fighting | Dark | Fairy)
        | (Steel, Fire | Water | Electric | Steel)
        | (Fairy, Fire | Poison | Steel) => 0.5,
        _ => 1.0,
    }
}

fn combined_effectiveness(attack: PokemonType, defender_types: &[PokemonType]) -> f64 {
    defender_types
        .iter()
        .fold(1.0, |total, kind| total * type_effectiveness(attack, *kind))
}

/// Calculates deterministic damage with a simplified Pokémon-style formula.
///
/// Integer arithmetic computes base damage, then STAB and type multipliers are
/// represented as exact fractions.  The final division rounds down predictably.
pub fn calculate_damage(attacker: &Pokemon, defender: &Pokemon, action: &Move) -> u16 {
    if action.power == 0 {
        return 0;
    }
    let effectiveness = combined_effectiveness(action.move_type, &defender.types);
    if effectiveness == 0.0 {
        return 0;
    }

    let level = u128::from(attacker.level);
    let power = u128::from(action.power);
    let attack = u128::from(attacker.attack);
    let defense = u128::from(defender.defense.max(1));
    let base = (((2 * level / 5 + 2) * power * attack / defense) / 50) + 2;

    let stab_numerator = if attacker.types.contains(&action.move_type) {
        3
    } else {
        2
    };
    let (effect_numerator, effect_denominator) = match effectiveness {
        0.25 => (1_u128, 4_u128),
        0.5 => (1, 2),
        1.0 => (1, 1),
        2.0 => (2, 1),
        4.0 => (4, 1),
        _ => (1, 1),
    };
    let damage = base
        .saturating_mul(stab_numerator)
        .saturating_mul(effect_numerator)
        / (2 * effect_denominator);
    damage.max(1).min(u128::from(u16::MAX)) as u16
}

/// Returns a winner if either active Pokémon has fainted.
pub fn check_winner(player: &Pokemon, opponent: &Pokemon) -> Option<Winner> {
    if opponent.hp == 0 {
        Some(Winner::Player)
    } else if player.hp == 0 {
        Some(Winner::Opponent)
    } else {
        None
    }
}

fn effectiveness_message(multiplier: f64) -> Option<&'static str> {
    if multiplier == 0.0 {
        Some("It doesn't affect the target!")
    } else if multiplier > 1.0 {
        Some("It's super effective!")
    } else if multiplier < 1.0 {
        Some("It's not very effective...")
    } else {
        None
    }
}

fn attack(attacker: &Pokemon, defender: &mut Pokemon, action: &Move, events: &mut Vec<String>) {
    events.push(format!("{} used {}!", attacker.name, action.name));
    let multiplier = combined_effectiveness(action.move_type, &defender.types);
    if let Some(message) = effectiveness_message(multiplier) {
        events.push(message.into());
    }
    let damage = calculate_damage(attacker, defender, action).min(defender.hp);
    defender.hp = defender.hp.saturating_sub(damage).min(defender.max_hp);
    events.push(format!("{} took {damage} damage!", defender.name));
    if defender.hp == 0 {
        events.push(format!("{} fainted!", defender.name));
    }
}

/// Resolves one complete turn. Equal speed is deliberately player-first.
pub fn execute_turn(
    player: &mut Pokemon,
    opponent: &mut Pokemon,
    player_move: usize,
    opponent_move: usize,
) -> Result<(Vec<String>, Option<Winner>), String> {
    let player_action = player
        .moves
        .get(player_move)
        .cloned()
        .ok_or_else(|| "Choose a listed move.".to_string())?;
    let opponent_action = opponent
        .moves
        .get(opponent_move)
        .cloned()
        .ok_or_else(|| "The opponent selected an unavailable move.".to_string())?;
    if player.hp == 0 || opponent.hp == 0 {
        return Err("A fainted Pokémon cannot battle.".into());
    }

    let mut events = Vec::new();
    if player.speed >= opponent.speed {
        attack(player, opponent, &player_action, &mut events);
        if let Some(winner) = check_winner(player, opponent) {
            events.push(format!("{} wins!", player.name));
            return Ok((events, Some(winner)));
        }
        attack(opponent, player, &opponent_action, &mut events);
    } else {
        attack(opponent, player, &opponent_action, &mut events);
        if let Some(winner) = check_winner(player, opponent) {
            events.push(format!("{} wins!", opponent.name));
            return Ok((events, Some(winner)));
        }
        attack(player, opponent, &player_action, &mut events);
    }
    let winner = check_winner(player, opponent);
    if let Some(result) = winner {
        let name = match result {
            Winner::Player => &player.name,
            Winner::Opponent => &opponent.name,
        };
        events.push(format!("{name} wins!"));
    }
    Ok((events, winner))
}

/// Temporary deterministic AI seam. A teammate can replace only this function.
fn choose_opponent_move(_opponent: &Pokemon) -> usize {
    0
}

/// Temporary starter data used until the team supplies database modules.
pub fn starter_roster() -> Vec<Pokemon> {
    use PokemonType::*;
    vec![
        Pokemon::new(
            "Bulbasaur",
            10,
            vec![Grass, Poison],
            45,
            49,
            49,
            45,
            vec![
                Move::new("Vine Whip", Grass, 45),
                Move::new("Tackle", Normal, 40),
            ],
        ),
        Pokemon::new(
            "Charmander",
            10,
            vec![Fire],
            39,
            52,
            43,
            65,
            vec![
                Move::new("Ember", Fire, 40),
                Move::new("Scratch", Normal, 40),
            ],
        ),
        Pokemon::new(
            "Squirtle",
            10,
            vec![Water],
            44,
            48,
            65,
            43,
            vec![
                Move::new("Water Gun", Water, 40),
                Move::new("Tackle", Normal, 40),
            ],
        ),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleState {
    NotStarted,
    Active,
    Finished,
}

pub struct CombatEngine {
    templates: Vec<Pokemon>,
    roster_views: Vec<PokemonView>,
    player: Option<Pokemon>,
    opponent: Option<Pokemon>,
    state: BattleState,
}

impl CombatEngine {
    pub fn new() -> Self {
        let templates = starter_roster();
        let roster_views = templates.iter().map(Pokemon::view).collect();
        Self {
            templates,
            roster_views,
            player: None,
            opponent: None,
            state: BattleState::NotStarted,
        }
    }

    fn update(&self, events: Vec<String>, winner: Option<Winner>) -> BattleUpdate {
        BattleUpdate {
            player: self.player.as_ref().expect("battle has player").view(),
            opponent: self.opponent.as_ref().expect("battle has opponent").view(),
            events,
            winner,
        }
    }
}

impl Default for CombatEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl BattleEngine for CombatEngine {
    fn roster(&self) -> &[PokemonView] {
        &self.roster_views
    }

    fn start(&mut self, pokemon: usize) -> Result<BattleUpdate, String> {
        let player = self
            .templates
            .get(pokemon)
            .cloned()
            .ok_or_else(|| "Choose a Pokémon from the roster.".to_string())?;
        let opponent_index = (pokemon + 1) % self.templates.len();
        let opponent = self.templates[opponent_index].clone();
        let opening = format!("{} faces {}!", player.name, opponent.name);
        self.player = Some(player);
        self.opponent = Some(opponent);
        self.state = BattleState::Active;
        Ok(self.update(vec![opening], None))
    }

    fn play_turn(&mut self, move_index: usize) -> Result<BattleUpdate, String> {
        match self.state {
            BattleState::NotStarted => return Err("Select a Pokémon to start a match.".into()),
            BattleState::Finished => {
                return Err("This battle is already over. Start a new match.".into())
            }
            BattleState::Active => {}
        }
        if self
            .player
            .as_ref()
            .and_then(|p| p.moves.get(move_index))
            .is_none()
        {
            return Err("Choose a listed move.".into());
        }
        let opponent_move =
            choose_opponent_move(self.opponent.as_ref().expect("active battle has opponent"));
        let (events, winner) = execute_turn(
            self.player.as_mut().expect("active battle has player"),
            self.opponent.as_mut().expect("active battle has opponent"),
            move_index,
            opponent_move,
        )?;
        if winner.is_some() {
            self.state = BattleState::Finished;
        }
        Ok(self.update(events, winner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pokemon(
        name: &str,
        kinds: Vec<PokemonType>,
        hp: u16,
        attack: u16,
        defense: u16,
        speed: u16,
        action: Move,
    ) -> Pokemon {
        Pokemon::new(name, 10, kinds, hp, attack, defense, speed, vec![action])
    }

    fn normal_move(power: u16) -> Move {
        Move::new("Hit", PokemonType::Normal, power)
    }

    #[test]
    fn neutral_damage() {
        let a = pokemon(
            "A",
            vec![PokemonType::Fire],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Water],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        assert_eq!(calculate_damage(&a, &d, &a.moves[0]), 6);
    }
    #[test]
    fn super_effective_damage() {
        let a = pokemon(
            "A",
            vec![PokemonType::Water],
            50,
            50,
            50,
            50,
            Move::new("Water", PokemonType::Water, 40),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Fire],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        assert_eq!(calculate_damage(&a, &d, &a.moves[0]), 18);
    }
    #[test]
    fn resisted_damage() {
        let a = pokemon(
            "A",
            vec![PokemonType::Fire],
            50,
            50,
            50,
            50,
            Move::new("Fire", PokemonType::Fire, 40),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Water],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        assert_eq!(calculate_damage(&a, &d, &a.moves[0]), 4);
    }
    #[test]
    fn immunity() {
        let a = pokemon(
            "A",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Ghost],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        assert_eq!(calculate_damage(&a, &d, &a.moves[0]), 0);
    }
    #[test]
    fn stab_bonus() {
        let stab = pokemon(
            "A",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let no_stab = pokemon(
            "A",
            vec![PokemonType::Fire],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Water],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        assert!(
            calculate_damage(&stab, &d, &stab.moves[0])
                > calculate_damage(&no_stab, &d, &no_stab.moves[0])
        );
    }
    #[test]
    fn dual_double_weakness() {
        assert_eq!(
            combined_effectiveness(
                PokemonType::Ice,
                &[PokemonType::Dragon, PokemonType::Flying]
            ),
            4.0
        );
    }
    #[test]
    fn dual_double_resistance() {
        assert_eq!(
            combined_effectiveness(
                PokemonType::Grass,
                &[PokemonType::Fire, PokemonType::Flying]
            ),
            0.25
        );
    }
    #[test]
    fn dual_immunity() {
        assert_eq!(
            combined_effectiveness(
                PokemonType::Electric,
                &[PokemonType::Water, PokemonType::Ground]
            ),
            0.0
        );
    }
    #[test]
    fn zero_defense_is_safe() {
        let a = pokemon(
            "A",
            vec![PokemonType::Normal],
            50,
            u16::MAX,
            50,
            50,
            normal_move(u16::MAX),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Normal],
            50,
            50,
            0,
            50,
            normal_move(40),
        );
        assert!(calculate_damage(&a, &d, &a.moves[0]) > 0);
    }
    #[test]
    fn minimum_nonimmune_damage() {
        let a = pokemon(
            "A",
            vec![PokemonType::Fire],
            50,
            0,
            50,
            50,
            Move::new("Spark", PokemonType::Electric, 1),
        );
        let d = pokemon(
            "D",
            vec![PokemonType::Grass],
            50,
            50,
            u16::MAX,
            50,
            normal_move(40),
        );
        assert_eq!(calculate_damage(&a, &d, &a.moves[0]), 1);
    }
    #[test]
    fn hp_cannot_underflow() {
        let mut a = pokemon(
            "A",
            vec![PokemonType::Normal],
            50,
            u16::MAX,
            50,
            60,
            normal_move(u16::MAX),
        );
        let mut d = pokemon(
            "D",
            vec![PokemonType::Normal],
            2,
            50,
            1,
            40,
            normal_move(40),
        );
        execute_turn(&mut a, &mut d, 0, 0).unwrap();
        assert_eq!(d.hp, 0);
    }

    #[test]
    fn faster_player_attacks_first() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            60,
            normal_move(40),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            40,
            normal_move(40),
        );
        let (e, _) = execute_turn(&mut a, &mut d, 0, 0).unwrap();
        assert!(e[0].starts_with("Player used"));
    }
    #[test]
    fn faster_opponent_attacks_first() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            40,
            normal_move(40),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            60,
            normal_move(40),
        );
        let (e, _) = execute_turn(&mut a, &mut d, 0, 0).unwrap();
        assert!(e[0].starts_with("Opponent used"));
    }
    #[test]
    fn equal_speed_is_player_first() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            50,
            50,
            50,
            50,
            normal_move(40),
        );
        let (e, _) = execute_turn(&mut a, &mut d, 0, 0).unwrap();
        assert!(e[0].starts_with("Player used"));
    }
    #[test]
    fn player_victory() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            50,
            500,
            50,
            60,
            normal_move(500),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            1,
            50,
            1,
            40,
            normal_move(40),
        );
        assert!(matches!(
            execute_turn(&mut a, &mut d, 0, 0).unwrap().1,
            Some(Winner::Player)
        ));
    }
    #[test]
    fn opponent_victory() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            1,
            50,
            1,
            40,
            normal_move(40),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            50,
            500,
            50,
            60,
            normal_move(500),
        );
        assert!(matches!(
            execute_turn(&mut a, &mut d, 0, 0).unwrap().1,
            Some(Winner::Opponent)
        ));
    }
    #[test]
    fn fainted_pokemon_cannot_retaliate() {
        let mut a = pokemon(
            "Player",
            vec![PokemonType::Normal],
            50,
            500,
            50,
            60,
            normal_move(500),
        );
        let mut d = pokemon(
            "Opponent",
            vec![PokemonType::Normal],
            1,
            50,
            1,
            40,
            normal_move(40),
        );
        let (e, _) = execute_turn(&mut a, &mut d, 0, 0).unwrap();
        assert_eq!(e.iter().filter(|line| line.contains(" used ")).count(), 1);
    }

    #[test]
    fn invalid_pokemon_selection() {
        let mut e = CombatEngine::new();
        assert!(e.start(99).is_err());
    }
    #[test]
    fn invalid_move_selection() {
        let mut e = CombatEngine::new();
        e.start(0).unwrap();
        assert!(e.play_turn(99).is_err());
    }
    #[test]
    fn turn_before_start_is_rejected() {
        assert!(CombatEngine::new().play_turn(0).is_err());
    }
    #[test]
    fn turn_after_completion_is_rejected() {
        let mut e = CombatEngine::new();
        e.start(0).unwrap();
        e.opponent.as_mut().unwrap().hp = 1;
        e.play_turn(0).unwrap();
        assert!(e.play_turn(0).is_err());
    }
    #[test]
    fn invalid_input_does_not_mutate_state() {
        let mut e = CombatEngine::new();
        let before = e.start(0).unwrap();
        assert!(e.play_turn(99).is_err());
        assert_eq!(e.player.as_ref().unwrap().hp, before.player.hp);
        assert_eq!(e.opponent.as_ref().unwrap().hp, before.opponent.hp);
    }
    #[test]
    fn new_match_resets_hp() {
        let mut e = CombatEngine::new();
        e.start(0).unwrap();
        e.play_turn(0).unwrap();
        let fresh = e.start(0).unwrap();
        assert_eq!(fresh.player.hp, fresh.player.max_hp);
        assert_eq!(fresh.opponent.hp, fresh.opponent.max_hp);
    }
    #[test]
    fn update_has_accurate_snapshots() {
        let mut e = CombatEngine::new();
        e.start(1).unwrap();
        let u = e.play_turn(0).unwrap();
        assert_eq!(u.player.hp, e.player.as_ref().unwrap().hp);
        assert_eq!(u.opponent.hp, e.opponent.as_ref().unwrap().hp);
        assert!(!u.events.is_empty());
    }
    #[test]
    fn complete_multi_turn_battle() {
        let mut e = CombatEngine::new();
        e.start(1).unwrap();
        let mut turns = 0;
        loop {
            turns += 1;
            let u = e.play_turn(0).unwrap();
            if u.winner.is_some() {
                assert!(turns > 1);
                assert!(u.player.hp == 0 || u.opponent.hp == 0);
                break;
            }
            assert!(turns < 20);
        }
    }
    #[test]
    fn all_eighteen_types_are_covered() {
        let types = [
            PokemonType::Normal,
            PokemonType::Fire,
            PokemonType::Water,
            PokemonType::Electric,
            PokemonType::Grass,
            PokemonType::Ice,
            PokemonType::Fighting,
            PokemonType::Poison,
            PokemonType::Ground,
            PokemonType::Flying,
            PokemonType::Psychic,
            PokemonType::Bug,
            PokemonType::Rock,
            PokemonType::Ghost,
            PokemonType::Dragon,
            PokemonType::Dark,
            PokemonType::Steel,
            PokemonType::Fairy,
        ];
        assert_eq!(types.len(), 18);
        for attack in types {
            for defense in types {
                assert!([0.0, 0.5, 1.0, 2.0].contains(&type_effectiveness(attack, defense)));
            }
        }
    }
    #[test]
    fn start_update_contains_only_opening_event() {
        let mut e = CombatEngine::new();
        let u = e.start(0).unwrap();
        assert_eq!(u.events.len(), 1);
        assert!(u.events[0].contains("faces"));
    }
}
