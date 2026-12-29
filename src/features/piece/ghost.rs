use bevy::prelude::*;

use crate::{
    features::{board::Board, piece::active::ActivePiece},
    global::{
        components::Position,
        constants::PADDING_SIZE,
        sets::{LockSet, PieceMovementSet},
        states::PlayState,
        util,
    },
};

pub struct GhostPlugin;

impl Plugin for GhostPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_ghost
                .after(PieceMovementSet)
                .after(LockSet)
                .run_if(in_state(PlayState::Falling)),
        )
        .add_systems(OnExit(PlayState::Falling), despawn_ghost_pieces)
        .add_systems(OnEnter(PlayState::Falling), spawn_ghost_pieces);
    }
}

#[derive(Component)]
pub struct GhostBlock;

fn ghost_positions(active_piece_positions: &[IVec2], board: &Board) -> Vec<IVec2> {
    let delta_y = board.bottom_legal_position(active_piece_positions);
    util::shifted(active_piece_positions, ivec2(0, -delta_y))
}

fn update_ghost(
    active_piece_state: Res<ActivePiece>,
    mut ghosts: Query<&mut Position, With<GhostBlock>>,
    board: Res<Board>,
) {
    if !active_piece_state.is_changed() && !board.is_changed() {
        return;
    }

    let active_piece_positions = active_piece_state.positions();
    let ghost_positions = ghost_positions(&active_piece_positions, &board);

    for (mut position, target) in ghosts.iter_mut().zip(ghost_positions.iter()) {
        **position = *target;
    }
}

fn spawn_ghost_pieces(
    mut commands: Commands,
    active_piece_state: Res<ActivePiece>,
    board: Res<Board>,
) {
    let block_size = Vec2::splat(1.0 - PADDING_SIZE);
    let ghost_positions = ghost_positions(&active_piece_state.positions(), &board);

    for pos in &ghost_positions {
        commands.spawn((
            GhostBlock,
            Transform::from_translation(util::translate_position_to_grid(*pos)),
            Position(*pos),
            Sprite::from_color(active_piece_state.color().with_alpha(0.15), block_size),
        ));
    }
}

fn despawn_ghost_pieces(ghost_pieces: Query<Entity, With<GhostBlock>>, mut commands: Commands) {
    for entity in &ghost_pieces {
        commands.entity(entity).despawn();
    }
}
