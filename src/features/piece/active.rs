use bevy::prelude::*;

use crate::{
    features::{board::Board, tetromino::Tetromino},
    global::{
        components::{ActiveBlock, Position},
        constants::ROTATION_CYCLES,
        util,
    },
};

#[derive(Resource)]
pub struct ActivePiece {
    tetromino: Tetromino,
    rotation: usize,
    anchor: Position,
}

impl ActivePiece {
    pub fn new(tetromino: Tetromino) -> Self {
        Self {
            tetromino,
            // TODO: Make them spawn so that it always touches the top? Or above the board?
            anchor: Position(ivec2(4, 16)),
            rotation: 0,
        }
    }

    pub fn with_anchor(mut self, anchor: IVec2) -> Self {
        self.anchor = Position(anchor);

        self
    }

    pub fn with_rotation(mut self, rotation: usize) -> Self {
        debug_assert!(
            rotation < self.tetromino.shape().offsets.len(),
            "rotation cannot be out of bounds"
        );

        self.rotation = rotation;

        self
    }

    pub fn color(&self) -> Color {
        self.tetromino.shape().color
    }

    pub fn positions(&self) -> Vec<IVec2> {
        util::shifted(&self.tetromino.shape().offsets[self.rotation], *self.anchor)
    }

    #[must_use = "must handle result"]
    pub fn try_shift(&mut self, board: &Board, shift: IVec2) -> bool {
        if board.can_occupy(&util::shifted(&self.positions(), shift)) {
            self.anchor.shift(shift);
            return true;
        }

        false
    }

    #[must_use = "must handle result"]
    pub fn try_rotate(&mut self, board: &Board) -> bool {
        let rotation_index = self.rotation;
        let next_rotation_index = (self.rotation + 1) % ROTATION_CYCLES;

        self.rotation = next_rotation_index;

        let result = self.try_shift(board, IVec2::ZERO);

        if !result {
            self.rotation = rotation_index;
        }

        result
    }

    pub fn hard_drop(&mut self, board: &Board) {
        let delta_y = board.bottom_legal_position(&self.positions());

        self.anchor.shift(ivec2(0, -delta_y));
    }
}

pub fn sync_active_piece_positions(
    active_piece_state: Res<ActivePiece>,
    mut query: Query<&mut Position, With<ActiveBlock>>,
) {
    if !active_piece_state.is_changed() {
        return;
    }

    let piece_positions = active_piece_state.positions();

    for (mut position, target) in query.iter_mut().zip(piece_positions.iter()) {
        **position = *target;
    }
}
