use bevy::prelude::*;

use crate::global::{
    components::Position,
    constants::{BOARD_HEIGHT, BOARD_WIDTH},
    util,
};

#[derive(Resource)]
pub struct Board {
    cells: [[Option<Entity>; BOARD_HEIGHT as usize]; BOARD_WIDTH as usize],
}

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Board>().add_systems(
            Update,
            sync_blocks_to_position.run_if(resource_changed::<Board>),
        );
    }
}

impl Default for Board {
    fn default() -> Self {
        Self {
            cells: [[None; BOARD_HEIGHT as usize]; BOARD_WIDTH as usize],
        }
    }
}

impl Board {
    pub fn in_bounds(pos: IVec2) -> bool {
        pos.x >= 0 && pos.x < BOARD_WIDTH && pos.y >= 0 && pos.y < BOARD_HEIGHT
    }

    pub fn is_occupied(&self, pos: IVec2) -> bool {
        Self::in_bounds(pos) && self.get(pos).is_some()
    }

    fn set(&mut self, pos: IVec2, entity: Entity) {
        if !Self::in_bounds(pos) {
            return;
        }

        self.cells[pos.x as usize][pos.y as usize] = Some(entity);
    }

    fn remove(&mut self, pos: IVec2) -> Option<Entity> {
        if !Self::in_bounds(pos) {
            return None;
        }

        self.cells[pos.x as usize][pos.y as usize].take()
    }

    pub fn get(&self, pos: IVec2) -> Option<Entity> {
        if !Self::in_bounds(pos) {
            return None;
        }

        self.cells[pos.x as usize][pos.y as usize]
    }

    #[must_use = "must handle result"]
    pub fn try_set_piece(&mut self, proposed: &[(IVec2, Entity)]) -> bool {
        debug_assert_eq!(proposed.len(), 4, "a piece must always consist of 4 blocks");

        let positions: Vec<IVec2> = proposed.iter().map(|(position, _)| *position).collect();

        if self.can_occupy(&positions) {
            for (position, entity) in proposed {
                self.set(*position, *entity);
            }

            return true;
        }

        false
    }

    pub fn can_occupy(&self, proposed: &[IVec2]) -> bool {
        proposed.iter().all(|proposed_position| {
            Self::in_bounds(*proposed_position) && !self.is_occupied(*proposed_position)
        })
    }

    pub fn bottom_legal_position(&self, current: &[IVec2]) -> i32 {
        let mut delta = 0;

        loop {
            let next = util::shifted(current, ivec2(0, -(delta + 1)));

            if !self.can_occupy(&next) {
                return delta;
            }

            delta += 1;
        }
    }

    pub fn is_at_bottom(&self, current: &[IVec2]) -> bool {
        self.bottom_legal_position(current) == 0
    }

    pub fn clear_rows_and_shift(&mut self, row_indexes: &[i32]) -> Vec<Entity> {
        let mut entities: Vec<Entity> = Vec::new();

        for row_index in row_indexes {
            for column_index in 0..BOARD_WIDTH {
                if let Some(entity) = self.remove(ivec2(column_index, *row_index)) {
                    entities.push(entity);
                }
            }
        }

        let mut cleared_rows_count = 0;

        for row_index in 0..BOARD_HEIGHT {
            if row_indexes.contains(&row_index) {
                cleared_rows_count += 1;
                continue;
            }

            for column_index in 0..BOARD_WIDTH {
                if let Some(entity) = self.remove(ivec2(column_index, row_index)) {
                    self.set(ivec2(column_index, row_index - cleared_rows_count), entity);
                }
            }
        }

        entities
    }

    pub fn full_rows(&self) -> Vec<i32> {
        (0..BOARD_HEIGHT)
            .filter(|y| (0..BOARD_WIDTH).all(|x| self.get(ivec2(x, *y)).is_some()))
            .collect()
    }

    pub fn occupied_blocks(&self) -> impl Iterator<Item = (IVec2, Entity)> {
        self.cells.iter().enumerate().flat_map(|(x, column)| {
            column
                .iter()
                .enumerate()
                .filter_map(move |(y, maybe_block)| {
                    maybe_block.map(|entity| (ivec2(x as i32, y as i32), entity))
                })
        })
    }
}

fn sync_blocks_to_position(board: Res<Board>, mut query: Query<&mut Position>) {
    for (target, entity) in board.occupied_blocks() {
        if let Ok(mut position) = query.get_mut(entity) {
            **position = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_board() {
        let mut cells = vec![];

        for x in 0..BOARD_HEIGHT {
            for y in 0..BOARD_WIDTH {}
        }
    }

    #[test]
    fn empty_board_has_no_full_rows() {}
}
