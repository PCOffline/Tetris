use bevy::prelude::*;

mod active;
mod clear;
mod fall;
mod ghost;
mod lock;
mod spawn;

pub struct PiecePlugin;

impl Plugin for PiecePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GravityTimer(Timer::from_seconds(0.5, TimerMode::Repeating)))
            .insert_resource(LockTimer::default())
            .add_message::<PieceLocked>()
            .add_message::<MovePiece>()
            .add_message::<RotatePiece>()
            .add_systems(
                Update,
                (
                    (
                        (
                            fall::move_piece,
                            fall::rotate_piece.run_if(on_message::<RotatePiece>),
                        )
                            .in_set(PieceMovementSet),
                        active::sync_active_piece_positions,
                        (
                            lock::lock_active_piece_on_bottom_collision,
                            lock::resolve_state_after_lock.run_if(on_message::<PieceLocked>),
                        )
                            .in_set(LockSet),
                    )
                        .chain()
                        .run_if(in_state(PlayState::Falling)),
                    (clear::animate_clearing_row, clear::delete_filled_row)
                        .chain()
                        .run_if(in_state(PlayState::Clearing)),
                )
                    .run_if(in_state(IsPaused::Unpaused)),
            )
            .add_systems(OnEnter(PlayState::Spawning), spawn::spawn_next_piece);

        let debug_config = app.world().get_resource::<DebugConfig>();
        let gravity = debug_config.is_none_or(|config| config.gravity);
        let ghost = debug_config.is_none();
        // let auto_start = debug_config.is_none_or(|config| config.auto_start);

        if gravity {
            app.add_systems(
                FixedUpdate,
                fall::apply_gravity
                    .run_if(in_state(PlayState::Falling))
                    .run_if(in_state(IsPaused::Unpaused)),
            );
        }

        if ghost {
            app.add_plugins(GhostPlugin);
        }
    }
}

pub use active::ActivePiece;
pub use spawn::spawn_piece;

use crate::{
    features::piece::{
        fall::GravityTimer,
        ghost::GhostPlugin,
        lock::{LockTimer, PieceLocked},
    },
    global::{
        messages::{MovePiece, RotatePiece},
        resources::DebugConfig,
        sets::{LockSet, PieceMovementSet},
        states::{IsPaused, PlayState},
    },
};
