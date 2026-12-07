// Base stats and moves for the battle roster.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub fn name(&self) -> &str {
        match self {
            PokemonType::Normal => "Normal",
            PokemonType::Fire => "Fire",
            PokemonType::Water => "Water",
            PokemonType::Electric => "Electric",
            PokemonType::Grass => "Grass",
            PokemonType::Ice => "Ice",
            PokemonType::Fighting => "Fighting",
            PokemonType::Poison => "Poison",
            PokemonType::Ground => "Ground",
            PokemonType::Flying => "Flying",
            PokemonType::Psychic => "Psychic",
            PokemonType::Bug => "Bug",
            PokemonType::Rock => "Rock",
            PokemonType::Ghost => "Ghost",
            PokemonType::Dragon => "Dragon",
            PokemonType::Dark => "Dark",
            PokemonType::Steel => "Steel",
            PokemonType::Fairy => "Fairy",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCategory {
    Physical,
    Special,
    Status,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub name: String,
    pub move_type: PokemonType,
    pub category: MoveCategory,
    pub power: u16,
    pub accuracy: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub special_attack: u16,
    pub special_defense: u16,
    pub speed: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pokemon {
    pub name: String,
    pub level: u16,
    pub types: Vec<PokemonType>,
    pub max_hp: u16,
    hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub special_attack: u16,
    pub special_defense: u16,
    pub speed: u16,
    pub moves: Vec<Move>,
}

impl Pokemon {
    pub fn new(
        name: &str,
        level: u16,
        types: Vec<PokemonType>,
        stats: Stats,
        moves: Vec<Move>,
    ) -> Pokemon {
        Pokemon {
            name: String::from(name),
            level,
            types,
            max_hp: stats.hp,
            hp: stats.hp,
            attack: stats.attack,
            defense: stats.defense,
            special_attack: stats.special_attack,
            special_defense: stats.special_defense,
            speed: stats.speed,
            moves,
        }
    }

    pub fn hp(&self) -> u16 {
        self.hp
    }

    pub fn moves(&self) -> &[Move] {
        self.moves.as_slice()
    }

    pub fn take_damage(&mut self, amount: u16) {
        if amount > self.hp {
            self.hp = 0;
        } else {
            self.hp -= amount;
        }
    }

    pub fn is_fainted(&self) -> bool {
        self.hp == 0
    }
}

fn make_move(name: &str) -> Move {
    match name {
        "Air Slash" => Move {
            name: String::from(name),
            move_type: PokemonType::Flying,
            category: MoveCategory::Special,
            power: 75,
            accuracy: 95,
        },
        "Cross Chop" => Move {
            name: String::from(name),
            move_type: PokemonType::Fighting,
            category: MoveCategory::Physical,
            power: 100,
            accuracy: 80,
        },
        "Crunch" => Move {
            name: String::from(name),
            move_type: PokemonType::Dark,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 100,
        },
        "Dark Pulse" => Move {
            name: String::from(name),
            move_type: PokemonType::Dark,
            category: MoveCategory::Special,
            power: 80,
            accuracy: 100,
        },
        "Dragon Claw" => Move {
            name: String::from(name),
            move_type: PokemonType::Dragon,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 100,
        },
        "Dragon Pulse" => Move {
            name: String::from(name),
            move_type: PokemonType::Dragon,
            category: MoveCategory::Special,
            power: 85,
            accuracy: 100,
        },
        "Earth Power" => Move {
            name: String::from(name),
            move_type: PokemonType::Ground,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Energy Ball" => Move {
            name: String::from(name),
            move_type: PokemonType::Grass,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Fire Punch" => Move {
            name: String::from(name),
            move_type: PokemonType::Fire,
            category: MoveCategory::Physical,
            power: 75,
            accuracy: 100,
        },
        "Flamethrower" => Move {
            name: String::from(name),
            move_type: PokemonType::Fire,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Flash Cannon" => Move {
            name: String::from(name),
            move_type: PokemonType::Steel,
            category: MoveCategory::Special,
            power: 80,
            accuracy: 100,
        },
        "Focus Blast" => Move {
            name: String::from(name),
            move_type: PokemonType::Fighting,
            category: MoveCategory::Special,
            power: 120,
            accuracy: 70,
        },
        "High Horsepower" => Move {
            name: String::from(name),
            move_type: PokemonType::Ground,
            category: MoveCategory::Physical,
            power: 95,
            accuracy: 95,
        },
        "Hydro Pump" => Move {
            name: String::from(name),
            move_type: PokemonType::Water,
            category: MoveCategory::Special,
            power: 110,
            accuracy: 80,
        },
        "Ice Beam" => Move {
            name: String::from(name),
            move_type: PokemonType::Ice,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Ice Punch" => Move {
            name: String::from(name),
            move_type: PokemonType::Ice,
            category: MoveCategory::Physical,
            power: 75,
            accuracy: 100,
        },
        "Iron Head" => Move {
            name: String::from(name),
            move_type: PokemonType::Steel,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 100,
        },
        "Iron Tail" => Move {
            name: String::from(name),
            move_type: PokemonType::Steel,
            category: MoveCategory::Physical,
            power: 100,
            accuracy: 75,
        },
        "Mega Punch" => Move {
            name: String::from(name),
            move_type: PokemonType::Normal,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 85,
        },
        "Megahorn" => Move {
            name: String::from(name),
            move_type: PokemonType::Bug,
            category: MoveCategory::Physical,
            power: 120,
            accuracy: 85,
        },
        "Moonblast" => Move {
            name: String::from(name),
            move_type: PokemonType::Fairy,
            category: MoveCategory::Special,
            power: 95,
            accuracy: 100,
        },
        "Play Rough" => Move {
            name: String::from(name),
            move_type: PokemonType::Fairy,
            category: MoveCategory::Physical,
            power: 90,
            accuracy: 90,
        },
        "Poison Jab" => Move {
            name: String::from(name),
            move_type: PokemonType::Poison,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 100,
        },
        "Power Whip" => Move {
            name: String::from(name),
            move_type: PokemonType::Grass,
            category: MoveCategory::Physical,
            power: 120,
            accuracy: 85,
        },
        "Psychic" => Move {
            name: String::from(name),
            move_type: PokemonType::Psychic,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Rock Slide" => Move {
            name: String::from(name),
            move_type: PokemonType::Rock,
            category: MoveCategory::Physical,
            power: 75,
            accuracy: 90,
        },
        "Shadow Ball" => Move {
            name: String::from(name),
            move_type: PokemonType::Ghost,
            category: MoveCategory::Special,
            power: 80,
            accuracy: 100,
        },
        "Sludge Bomb" => Move {
            name: String::from(name),
            move_type: PokemonType::Poison,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Stone Edge" => Move {
            name: String::from(name),
            move_type: PokemonType::Rock,
            category: MoveCategory::Physical,
            power: 100,
            accuracy: 80,
        },
        "Thunder Punch" => Move {
            name: String::from(name),
            move_type: PokemonType::Electric,
            category: MoveCategory::Physical,
            power: 75,
            accuracy: 100,
        },
        "Thunderbolt" => Move {
            name: String::from(name),
            move_type: PokemonType::Electric,
            category: MoveCategory::Special,
            power: 90,
            accuracy: 100,
        },
        "Waterfall" => Move {
            name: String::from(name),
            move_type: PokemonType::Water,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 100,
        },
        "Wing Attack" => Move {
            name: String::from(name),
            move_type: PokemonType::Flying,
            category: MoveCategory::Physical,
            power: 60,
            accuracy: 100,
        },
        "Zen Headbutt" => Move {
            name: String::from(name),
            move_type: PokemonType::Psychic,
            category: MoveCategory::Physical,
            power: 80,
            accuracy: 90,
        },
        _ => panic!("Unknown move: {name}"),
    }
}

pub fn roster() -> Vec<Pokemon> {
    vec![
        Pokemon::new(
            "Venusaur",
            10,
            vec![PokemonType::Grass, PokemonType::Poison],
            Stats {
                hp: 80,
                attack: 82,
                defense: 83,
                special_attack: 100,
                special_defense: 100,
                speed: 80,
            },
            vec![
                make_move("Energy Ball"),
                make_move("Sludge Bomb"),
                make_move("Earth Power"),
                make_move("Power Whip"),
            ],
        ),
        Pokemon::new(
            "Charizard",
            10,
            vec![PokemonType::Fire, PokemonType::Flying],
            Stats {
                hp: 78,
                attack: 84,
                defense: 78,
                special_attack: 109,
                special_defense: 85,
                speed: 100,
            },
            vec![
                make_move("Flamethrower"),
                make_move("Air Slash"),
                make_move("Dragon Pulse"),
                make_move("Focus Blast"),
            ],
        ),
        Pokemon::new(
            "Blastoise",
            10,
            vec![PokemonType::Water],
            Stats {
                hp: 79,
                attack: 83,
                defense: 100,
                special_attack: 85,
                special_defense: 105,
                speed: 78,
            },
            vec![
                make_move("Hydro Pump"),
                make_move("Ice Beam"),
                make_move("Dark Pulse"),
                make_move("Flash Cannon"),
            ],
        ),
        Pokemon::new(
            "Raichu",
            10,
            vec![PokemonType::Electric],
            Stats {
                hp: 60,
                attack: 90,
                defense: 55,
                special_attack: 90,
                special_defense: 80,
                speed: 110,
            },
            vec![
                make_move("Thunderbolt"),
                make_move("Play Rough"),
                make_move("Focus Blast"),
                make_move("Iron Tail"),
            ],
        ),
        Pokemon::new(
            "Alakazam",
            10,
            vec![PokemonType::Psychic],
            Stats {
                hp: 55,
                attack: 50,
                defense: 45,
                special_attack: 135,
                special_defense: 95,
                speed: 120,
            },
            vec![
                make_move("Psychic"),
                make_move("Shadow Ball"),
                make_move("Focus Blast"),
                make_move("Energy Ball"),
            ],
        ),
        Pokemon::new(
            "Machamp",
            10,
            vec![PokemonType::Fighting],
            Stats {
                hp: 90,
                attack: 130,
                defense: 80,
                special_attack: 65,
                special_defense: 85,
                speed: 55,
            },
            vec![
                make_move("Cross Chop"),
                make_move("Rock Slide"),
                make_move("Ice Punch"),
                make_move("Poison Jab"),
            ],
        ),
        Pokemon::new(
            "Gengar",
            10,
            vec![PokemonType::Ghost, PokemonType::Poison],
            Stats {
                hp: 60,
                attack: 65,
                defense: 60,
                special_attack: 130,
                special_defense: 75,
                speed: 110,
            },
            vec![
                make_move("Shadow Ball"),
                make_move("Sludge Bomb"),
                make_move("Thunderbolt"),
                make_move("Focus Blast"),
            ],
        ),
        Pokemon::new(
            "Golem",
            10,
            vec![PokemonType::Rock, PokemonType::Ground],
            Stats {
                hp: 80,
                attack: 120,
                defense: 130,
                special_attack: 55,
                special_defense: 65,
                speed: 45,
            },
            vec![
                make_move("Stone Edge"),
                make_move("High Horsepower"),
                make_move("Fire Punch"),
                make_move("Thunder Punch"),
            ],
        ),
        Pokemon::new(
            "Lapras",
            10,
            vec![PokemonType::Water, PokemonType::Ice],
            Stats {
                hp: 130,
                attack: 85,
                defense: 80,
                special_attack: 85,
                special_defense: 95,
                speed: 60,
            },
            vec![
                make_move("Waterfall"),
                make_move("Ice Beam"),
                make_move("Thunderbolt"),
                make_move("Megahorn"),
            ],
        ),
        Pokemon::new(
            "Snorlax",
            10,
            vec![PokemonType::Normal],
            Stats {
                hp: 160,
                attack: 110,
                defense: 65,
                special_attack: 65,
                special_defense: 110,
                speed: 30,
            },
            vec![
                make_move("Mega Punch"),
                make_move("Crunch"),
                make_move("High Horsepower"),
                make_move("Zen Headbutt"),
            ],
        ),
        Pokemon::new(
            "Dragonite",
            10,
            vec![PokemonType::Dragon, PokemonType::Flying],
            Stats {
                hp: 91,
                attack: 134,
                defense: 95,
                special_attack: 100,
                special_defense: 100,
                speed: 80,
            },
            vec![
                make_move("Dragon Claw"),
                make_move("Wing Attack"),
                make_move("Fire Punch"),
                make_move("Iron Head"),
            ],
        ),
        Pokemon::new(
            "Clefable",
            10,
            vec![PokemonType::Fairy],
            Stats {
                hp: 95,
                attack: 70,
                defense: 73,
                special_attack: 95,
                special_defense: 90,
                speed: 60,
            },
            vec![
                make_move("Moonblast"),
                make_move("Flamethrower"),
                make_move("Thunderbolt"),
                make_move("Psychic"),
            ],
        ),
    ]
}
