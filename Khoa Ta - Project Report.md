# Pokémon Battle Simulator

**CptS 355 - Programming Language Design**

**Student** Khoa Ta  
**Other group members** Jim Kino, Zachary Marseglia, Kevin Herrera

## Shared project overview

Our group made a Pokémon Battle Simulator using Rust. The game runs in the terminal and lets the player pick a Pokémon and battle against the computer. The player can choose moves, see how much health each Pokémon has, read what happens during each turn, and find out who wins. We split the work into four parts: the battle engine, the Pokémon data, the user interface, and the opponent AI. One of the hardest parts was making sure everyone's code worked together. We used the same Pokémon data across the project so we would not have different versions of the same information. We also used a Rust trait called BattleEngine to connect the game rules to the user interface. This meant we could work on our own parts without having to change everyone else's code. The battle engine, Pokémon data, and user interface were merged into the main branch, while the opponent AI was worked on separately.

We used many things we learned in class. Structs helped us store Pokémon stats and moves, and enums helped us represent different Pokémon types. We used match expressions to handle different kinds of moves. Ownership and borrowing helped us decide when parts of the program could read or change data. We also wrote tests to check that The battle rules worked as expected. This project helped us see how the Rust concepts we learned in class can be used to build a real program with other people.

## My component and what I learned

I built the terminal interface using Ratatui and Crossterm. My component handles numbered commands for selecting a Pokémon and choosing moves, displays both Pokémon’s HP and the battle log, and shows the result with a replay option. I used an App struct to own the input String and log vector. A Screen enum represents selection, battle, and results, with each variant carrying the data it needs.

Pattern matching connects these types to the interface’s behavior. My code matches on Screen to decide which commands are available and on Result to accept valid input or display feedback. Matching on Option<Winner> determines whether to continue the battle or show the results. This helped me understand how Rust makes alternatives explicit and checks that match expressions handle them.

I connected my interface to Zachary’s engine through the BattleEngine trait. The UI sends a selection and receives a BattleUpdate containing display snapshots and new events. Those snapshots expose Kevin’s Pokémon data to the UI. Jim’s opponent decision feeds into the engine’s turn resolution, so the UI displays the outcome through the same interface. Building the screens with DemoEngine first helped me work while the engine developed.

I learned how ownership and borrowing shape module boundaries. My UI owns its display state and borrows the engine mutably when submitting actions. Ratatui’s drawing closure also borrows a mutable Frame. These interfaces made it clearer which component controls each piece of state and how separate modules can work together.
