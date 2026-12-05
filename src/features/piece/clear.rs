use bevy::prelude::*;

use crate::{
    features::board::Board,
    global::{constants::BOARD_WIDTH, states::PlayState},
};

#[derive(Resource, Debug)]
pub struct Clearing {
    pub timer: Timer,
    pub row_indexes: Vec<i32>,
}

pub fn animate_clearing_row(
    mut clearing: ResMut<Clearing>,
    board: Res<Board>,
    time: Res<Time>,
    mut query: Query<&mut Sprite>,
) {
    clearing.timer.tick(time.delta());

    if clearing.timer.is_finished() {
        return;
    }

    let alpha = 1.0 - clearing.timer.fraction();

    for row_index in &clearing.row_indexes {
        for column_index in 0..BOARD_WIDTH {
            if let Some(entity) = board.get(ivec2(column_index, *row_index))
                && let Ok(mut sprite) = query.get_mut(entity)
            {
                sprite.color.set_alpha(alpha);
            }
        }
    }
}

pub fn delete_filled_row(
    mut commands: Commands,
    mut board: ResMut<Board>,
    clearing: Res<Clearing>,
    mut play_state: ResMut<NextState<PlayState>>,
) {
    if !clearing.timer.is_finished() {
        return;
    }

    let entities = board.clear_rows_and_shift(&clearing.row_indexes);

    for entity in entities {
        commands.entity(entity).despawn();
    }

    commands.remove_resource::<Clearing>();
    play_state.set(PlayState::Spawning);
}
