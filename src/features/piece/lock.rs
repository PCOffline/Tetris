use bevy::prelude::*;

use crate::{
    features::{
        board::Board,
        piece::{active::ActivePiece, clear::Clearing},
    },
    global::{
        components::{ActiveBlock, Position},
        states::PlayState,
    },
};

#[derive(Message)]
pub struct PieceLocked;

#[derive(Resource, Deref, DerefMut)]
pub struct LockTimer(pub Timer);

pub fn lock_active_piece_on_bottom_collision(
    mut commands: Commands,
    active_piece_query: Populated<(&Position, Entity), With<ActiveBlock>>,
    active_piece_state: Res<ActivePiece>,
    mut board: ResMut<Board>,
    mut piece_locked_message: MessageWriter<PieceLocked>,
    time: Res<Time>,
    mut lock_timer: ResMut<LockTimer>,
) {
    let piece_positions: Vec<IVec2> = active_piece_state.positions();

    if !board.is_at_bottom(&piece_positions) {
        lock_timer.reset();
        return;
    }

    lock_timer.tick(time.delta());

    if lock_timer.is_finished() {
        let piece: Vec<(IVec2, Entity)> = active_piece_query
            .iter()
            .map(|(position, entity)| (position.0, entity))
            .collect();

        let result = board.try_set_piece(&piece);
        assert!(result, "Locking a piece shouldn't fail after check.");

        for (_, entity) in active_piece_query.iter() {
            commands.entity(entity).remove::<Position>();
            commands.entity(entity).remove::<ActiveBlock>();
        }

        piece_locked_message.write(PieceLocked);
    }
}

pub fn resolve_state_after_lock(
    mut commands: Commands,
    board: Res<Board>,
    mut play_state: ResMut<NextState<PlayState>>,
    mut lock_timer: ResMut<LockTimer>,
) {
    lock_timer.reset();
    let full_x_index = board.full_rows();

    if full_x_index.is_empty() {
        play_state.set(PlayState::Spawning);
    } else {
        commands.insert_resource(Clearing {
            timer: Timer::from_seconds(0.3, TimerMode::Once),
            x_indexes: full_x_index,
        });
        play_state.set(PlayState::Clearing);
    }
}
