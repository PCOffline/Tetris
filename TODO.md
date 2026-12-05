# Tetris — TODO

## Phase 1: Core Mechanics
- [x] Board grid & camera setup
- [x] Spawn a piece
- [x] Gravity
- [x] Collision detection
- [x] Lock piece on collision
- [x] Left/right movement
- [x] Soft drop
- [x] Hard drop
- [x] Piece rotation clockwise
- [ ] Piece rotation counter-clockwise
- [ ] Wall kick
- [x] Collision detection for lateral movement

## Phase 2: Piece System
- [x] Define all 7 tetrominoes with shapes and rotations
- [x] Random piece spawning
- [ ] Piece preview
- [ ] Piece bag
- [ ] Hold piece

## Phase 3: Line Clearing & Scoring
- [x] Detect full rows
- [x] Remove full rows from board
- [x] Line clear animation
- [ ] Shift rows down after clearing
- [ ] Score system
- [ ] Level system
- [ ] Speed scaling
- [ ] Combo tracking

## Phase 4: Game State
- [x] Game over detection
- [ ] Game over screen
- [ ] Start / title screen
- [ ] Pause menu
- [ ] Restart functionality

## Phase 5: Aesthetics & Polish
- [x] Unique color per tetromino type
- [x] Board border / frame
- [x] Lock delay
- [ ] Background
- [ ] Grid lines
- [x] Ghost piece
- [ ] Piece spawn animation
- [ ] Screen shake or flash on Tetris
- [ ] Particle effects on line clear

## Phase 6: UI & HUD
- [ ] Score display
- [ ] Level display
- [ ] Lines cleared counter
- [ ] Next piece preview box
- [ ] Hold piece display box
- [ ] High score

## Phase 7: Audio
- [ ] Background music
- [ ] Sound effect: piece move
- [ ] Sound effect: piece rotate
- [ ] Sound effect: piece lock / land
- [ ] Sound effect: line clear
- [ ] Sound effect: Tetris
- [ ] Sound effect: game over

## Phase 8: Nice-to-Haves
- [ ] T-spin detection & bonus scoring
- [ ] Adjustable controls / key remapping
- [ ] DAS for smooth left/right holding
- [ ] Configurable settings
- [ ] Back-to-back bonus

## Phase 9: Refactors
- [x] Drive the game flow through states
- [x] Make pause a separate sub-state
- [x] Make `Board` the owner of landed blocks
- [x] Keep the active piece's state internal
- [x] Split the piece logic into modules
- [ ] Replace `Position` components with state held by the active piece and `Board`
- [ ] Review which module owns each system and resource
- [ ] Make invalid board and piece states impossible through types
- [ ] Clean up startup and debug configuration

## Phase 10: Concepts to Learn
- [x] States and sub-states
- [x] System ordering and schedules
- [x] Query iteration order
- [x] Single source of truth
- [x] Run conditions
- [ ] Deferred `Commands`
- [ ] Messages vs states
- [ ] Change detection
- [x] Marker components
- [x] Module privacy and invariants
- [ ] Plugin design
- [ ] Rust naming conventions
- [ ] Unit testing game logic
