//! Deterministic, simplified Pokémon battle mechanics.
//!
//! Uses Kevin's roster and Pokémon data model.

use crate::battle::{BattleEngine, BattleUpdate, PokemonView, Winner};
use crate::pokemon::{roster, Move, MoveCategory, Pokemon, PokemonType};
use rand::RngExt;

fn pokemon_view(pokemon: &Pokemon) -> PokemonView {
    PokemonView {
        name: pokemon.name.clone(),
        kind: pokemon
            .types
            .iter()
            .map(PokemonType::name)
            .collect::<Vec<_>>()
            .join("/"),
        hp: pokemon.hp(),
        max_hp: pokemon.max_hp,
        moves: pokemon
            .moves()
            .iter()
            .map(|action| action.name.clone())
            .collect(),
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
    let (attack, defense) = match action.category {
        MoveCategory::Physical => (attacker.attack, defender.defense),
        MoveCategory::Special => (attacker.special_attack, defender.special_defense),
        MoveCategory::Status => return 0,
    };
    let attack = u128::from(attack);
    let defense = u128::from(defense.max(1));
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
    if opponent.is_fainted() {
        Some(Winner::Player)
    } else if player.is_fainted() {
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
    if action.category == MoveCategory::Status {
        events.push("Status effects are not implemented.".into());
        return;
    }
    let multiplier = combined_effectiveness(action.move_type, &defender.types);
    if let Some(message) = effectiveness_message(multiplier) {
        events.push(message.into());
    }
    let damage = calculate_damage(attacker, defender, action).min(defender.hp());
    defender.take_damage(damage);
    events.push(format!("{} took {damage} damage!", defender.name));
    if defender.is_fainted() {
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
        .moves()
        .get(player_move)
        .cloned()
        .ok_or_else(|| "Choose a listed move.".to_string())?;
    let opponent_action = opponent
        .moves()
        .get(opponent_move)
        .cloned()
        .ok_or_else(|| "The opponent selected an unavailable move.".to_string())?;
    if player.is_fainted() || opponent.is_fainted() {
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

/// Determines opponent AI's moves
fn choose_opponent_move(opponent: &Pokemon, player: &Pokemon) -> usize {
    let mut rng = rand::rng();
    let mut priority = [0.0; 4]; //priority weight for each move

    //iterate through each move and calculate priority to use each move
    for (i, moves) in opponent.moves.iter().enumerate() {
        priority[i] += moves.power as f64;
        priority[i] *= combined_effectiveness(moves.move_type, &player.types);
        priority[i] *= moves.accuracy as f64;
        priority[i] *= rng.random_range(0.85..=1.15) //randomize so opponent does not always use the same move every turn
    }

    //output move with highest priority
    let max_score = priority.iter().copied().reduce(f64::max).unwrap_or(0.0);
    let best_indices: Vec<usize> = priority.iter().enumerate().filter_map(|(i, &score)| (score == max_score).then_some(i)).collect();
    *best_indices.first().unwrap_or(&0)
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
        let templates = roster();
        let roster_views = templates.iter().map(pokemon_view).collect();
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
            player: pokemon_view(self.player.as_ref().expect("battle has player")),
            opponent: pokemon_view(self.opponent.as_ref().expect("battle has opponent")),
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
            .and_then(|p| p.moves().get(move_index))
            .is_none()
        {
            return Err("Choose a listed move.".into());
        }
        let opponent_move =
            choose_opponent_move(self.opponent.as_ref().expect("active battle has opponent"), self.player.as_ref().expect("active battle has player"));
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
    use crate::pokemon::Stats;

    fn pokemon(
        name: &str,
        kinds: Vec<PokemonType>,
        hp: u16,
        attack: u16,
        defense: u16,
        speed: u16,
        action: Move,
    ) -> Pokemon {
        Pokemon::new(
            name,
            10,
            kinds,
            Stats {
                hp,
                attack,
                defense,
                special_attack: attack,
                special_defense: defense,
                speed,
            },
            vec![action],
        )
    }

    fn test_move(name: &str, move_type: PokemonType, power: u16) -> Move {
        Move {
            name: name.into(),
            move_type,
            category: MoveCategory::Physical,
            power,
            accuracy: 100,
        }
    }

    #[test]
    fn move_category_selects_both_combat_stats() {
        use PokemonType::{Fire, Water};
        let mut attacker = pokemon("A", vec![Fire], 50, 50, 50, 50, normal_move(40));
        attacker.special_attack = 100;
        let mut defender = pokemon("D", vec![Water], 50, 50, 50, 50, normal_move(40));
        defender.special_defense = 25;
        let mut action = normal_move(40);
        assert_eq!(calculate_damage(&attacker, &defender, &action), 6);
        action.category = MoveCategory::Special;
        assert_eq!(calculate_damage(&attacker, &defender, &action), 21);
        action.category = MoveCategory::Status;
        assert_eq!(calculate_damage(&attacker, &defender, &action), 0);
    }

    #[test]
    fn menu_uses_kevin_roster_order_and_moves() {
        let engine = CombatEngine::new();
        let data = roster();
        assert_eq!(engine.roster().len(), data.len());
        for (view, pokemon) in engine.roster().iter().zip(data) {
            assert_eq!(view.name, pokemon.name);
            assert_eq!(
                view.moves,
                pokemon
                    .moves()
                    .iter()
                    .map(|action| action.name.clone())
                    .collect::<Vec<_>>()
            );
        }
    }

    fn normal_move(power: u16) -> Move {
        test_move("Hit", PokemonType::Normal, power)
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
            test_move("Water", PokemonType::Water, 40),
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
            test_move("Fire", PokemonType::Fire, 40),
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
            test_move("Spark", PokemonType::Electric, 1),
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
        assert_eq!(d.hp(), 0);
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
        e.start(2).unwrap();
        let opponent = e.opponent.as_mut().unwrap();
        opponent.take_damage(opponent.hp() - 1);
        assert!(matches!(
            e.play_turn(0).unwrap().winner,
            Some(Winner::Player)
        ));
        assert!(e.play_turn(0).is_err());
    }
    #[test]
    fn invalid_input_does_not_mutate_state() {
        let mut e = CombatEngine::new();
        let before = e.start(0).unwrap();
        assert!(e.play_turn(99).is_err());
        assert_eq!(e.player.as_ref().unwrap().hp(), before.player.hp);
        assert_eq!(e.opponent.as_ref().unwrap().hp(), before.opponent.hp);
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
        assert_eq!(u.player.hp, e.player.as_ref().unwrap().hp());
        assert_eq!(u.opponent.hp, e.opponent.as_ref().unwrap().hp());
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
