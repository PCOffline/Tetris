use bevy::prelude::*;

use crate::{
    features::{
        board::Board,
        piece::{active::ActivePiece, lock::LockTimer},
    },
    global::messages::{MovePiece, Movement},
};

#[derive(Resource, Deref, DerefMut)]
pub struct GravityTimer(pub Timer);

pub fn apply_gravity(
    time: Res<Time>,
    mut gravity_timer: ResMut<GravityTimer>,
    board: Res<Board>,
    mut active_piece: ResMut<ActivePiece>,
) {
    gravity_timer.tick(time.delta());

    #[expect(
        clippy::let_underscore_must_use,
        reason = "Gravity may keep working even when the piece reached bottom"
    )]
    if gravity_timer.just_finished() {
        let _ = active_piece.try_shift(&board, IVec2::NEG_Y);
    }
}

pub fn move_piece(
    mut active_piece: ResMut<ActivePiece>,
    mut reader: MessageReader<MovePiece>,
    mut lock_timer: ResMut<LockTimer>,
    board: Res<Board>,
) {
    for movement in reader.read() {
        match movement.0 {
            Movement::Down => {
                if !active_piece.try_shift(&board, IVec2::NEG_Y) {
                    lock_timer.finish();
                }
            }
            Movement::Right => {
                if active_piece.try_shift(&board, IVec2::X) {
                    lock_timer.on_piece_moved(board.is_at_bottom(&active_piece.positions()));
                }
            }
            Movement::Left => {
                if active_piece.try_shift(&board, IVec2::NEG_X) {
                    lock_timer.on_piece_moved(board.is_at_bottom(&active_piece.positions()));
                }
            }
            Movement::HardDrop => {
                active_piece.hard_drop(&board);
                lock_timer.finish();
            }
        }
    }
}

pub fn rotate_piece(
    mut active_piece: ResMut<ActivePiece>,
    board: Res<Board>,
    mut lock_timer: ResMut<LockTimer>,
) {
    if active_piece.try_rotate(&board) {
        lock_timer.on_piece_moved(board.is_at_bottom(&active_piece.positions()));
    }
}
