use crate::{
    features::{board::Board, piece::active::ActivePiece, tetromino::TETROMINOES},
    global::{
        components::{ActiveBlock, Block, Position},
        constants::PADDING_SIZE,
        states::{GameState, PlayState},
        util,
    },
};
use bevy::prelude::*;
use rand::seq::IndexedRandom;

pub fn spawn_piece(commands: &mut Commands, piece: &ActivePiece) {
    let block_size = Vec2::splat(1.0 - PADDING_SIZE);

    for pos in &piece.positions() {
        commands.spawn((
            Block,
            Transform::from_translation(util::translate_position_to_grid(*pos)),
            Position(*pos),
            Sprite::from_color(piece.color(), block_size), // Add some padding for visual separation
            ActiveBlock,
        ));
    }
}

pub fn spawn_next_piece(
    mut commands: Commands,
    mut play_state: ResMut<NextState<PlayState>>,
    mut game_state: ResMut<NextState<GameState>>,
    board: Res<Board>,
) {
    let tetromino = TETROMINOES
        .choose(&mut rand::rng())
        .expect("the list of tetrominoes can never be empty");

    let active_piece = ActivePiece::new(*tetromino);

    if board.can_occupy(&active_piece.positions()) {
        spawn_piece(&mut commands, &active_piece);
        play_state.set(PlayState::Falling);
        commands.insert_resource(active_piece);
    } else {
        game_state.set(GameState::Ended);
    }
}
