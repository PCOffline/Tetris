use crate::{
    features::{
        board::Board,
        piece::{active::ActivePiece, fall::GravityTimer},
        tetromino::TETROMINOES,
    },
    global::{
        components::{ActiveBlock, Block, Position},
        constants::PADDING_SIZE,
        states::{GameState, PlayState},
        util,
    },
};
use bevy::prelude::*;
use rand::seq::IndexedRandom;

pub fn spawn_piece(commands: &mut Commands, piece: &ActivePiece) -> Vec<Entity> {
    let block_size = Vec2::splat(1.0 - PADDING_SIZE);

    let mut entity_ids: Vec<Entity> = Vec::with_capacity(4);

    for pos in &piece.positions() {
        entity_ids.push(
            commands
                .spawn((
                    Block,
                    Transform::from_translation(util::translate_position_to_grid(*pos)),
                    Position(*pos),
                    Sprite::from_color(piece.color(), block_size), // Add some padding for visual separation
                ))
                .id(),
        );
    }

    entity_ids
}

pub fn spawn_next_piece(
    mut commands: Commands,
    mut play_state: ResMut<NextState<PlayState>>,
    mut game_state: ResMut<NextState<GameState>>,
    board: Res<Board>,
    mut gravity_timer: ResMut<GravityTimer>,
) {
    let tetromino = TETROMINOES
        .choose(&mut rand::rng())
        .expect("the list of tetrominoes can never be empty");

    let active_piece = ActivePiece::new(*tetromino);

    if board.can_occupy(&active_piece.positions()) {
        for entity in spawn_piece(&mut commands, &active_piece) {
            commands.entity(entity).insert(ActiveBlock);
        }

        gravity_timer.reset();
        play_state.set(PlayState::Falling);
        commands.insert_resource(active_piece);
    } else {
        game_state.set(GameState::Ended);
    }
}
