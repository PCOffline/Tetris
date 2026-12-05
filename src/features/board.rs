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

    fn entity(x: i32, y: i32) -> Entity {
        Entity::from_raw_u32((x * BOARD_WIDTH + y * BOARD_HEIGHT).unsigned_abs())
            .expect("Entity should generate properly")
    }

    fn fill_row(board: &mut Board, y: i32) {
        for x in 0..BOARD_WIDTH {
            board.set(ivec2(x, y), entity(x, y));
        }
    }

    fn fill_row_by_filter(board: &mut Board, y: i32, predicate: impl Fn(i32) -> bool) {
        for x in 0..BOARD_WIDTH {
            if predicate(x) {
                board.set(ivec2(x, y), entity(x, y));
            }
        }
    }

    #[test]
    fn empty_board_has_no_full_rows() {
        let board = Board::default();

        assert!(
            board.full_rows().is_empty(),
            "An empty board shouldn't contain any full rows"
        );
    }

    #[test]
    fn single_full_row() {
        let mut board = Board::default();

        fill_row(&mut board, 1);

        assert_eq!(
            board.full_rows(),
            vec![1],
            "A board with a filled row should return 1 full row"
        );
    }

    #[test]
    fn drop_rows_after_clear() {
        let mut board = Board::default();

        fill_row(&mut board, 0);
        fill_row_by_filter(&mut board, 1, |x| x % 2 == 0);
        fill_row(&mut board, 2);
        fill_row_by_filter(&mut board, 3, |x| x % 2 == 1);

        let expected_blocks: Vec<(IVec2, Entity)> = board
            .occupied_blocks()
            .filter(|(pos, _)| pos.y == 1 || pos.y == 3)
            .map(|(pos, entity)| {
                if pos.y == 1 {
                    (ivec2(pos.x, 0), entity)
                } else {
                    (ivec2(pos.x, 1), entity)
                }
            })
            .collect();

        assert_eq!(
            board.clear_rows_and_shift(&[0, 2]).len(),
            BOARD_WIDTH as usize * 2,
            "Board clear should return 2 full rows of entities"
        );

        assert_eq!(
            board.full_rows().len(),
            0,
            "After clearing and shifting, no full rows should remain"
        );

        let actual_blocks: Vec<(IVec2, Entity)> = board.occupied_blocks().collect();

        assert_eq!(
            actual_blocks.len(),
            expected_blocks.len(),
            "only the two scattered rows should remain after clearing"
        );

        for expected_block in expected_blocks {
            assert!(
                actual_blocks.contains(&expected_block),
                "mismatched position! expected: {expected_block:?}",
            );
        }
    }

    #[test]
    fn set_piece_on_occupied_slot() {
        let mut board = Board::default();

        let block = (ivec2(0, 0), entity(0, 0));
        board.set(block.0, block.1);
        assert!(
            board.get(ivec2(0, 0)).is_some(),
            "Setting a block on the board should return that block via get"
        );

        let positions = [ivec2(0, 0), ivec2(1, 0), ivec2(2, 0), ivec2(3, 0)];

        let slice: Vec<(IVec2, Entity)> = positions
            .iter()
            .map(|pos| (*pos, entity(pos.x, pos.y)))
            .collect();

        assert!(
            !board.try_set_piece(&slice),
            "Cannot set a piece for an occupied block"
        );

        assert_eq!(
            board.occupied_blocks().collect::<Vec<(IVec2, Entity)>>(),
            vec![block],
            "After a failed try_set_piece, board shouldn't change"
        );
    }

    #[test]
    fn occupied_blocks() {
        let mut board = Board::default();

        let block = (ivec2(2, 5), entity(2, 5));
        board.set(block.0, block.1);

        assert_eq!(
            board.occupied_blocks().collect::<Vec<(IVec2, Entity)>>(),
            vec![block]
        );
    }
}
