

use crate::state::{State};


// get (x,y) coordinates from array index
macro_rules! coords {
    ($i:expr) => {
        ($i%8, $i/8)
    };
}

// get actual array index from coordinates
#[macro_export]
macro_rules! index {
    ($x:expr, $y:expr) => {
       (($y) * 8 + ($x)) 
    };
}


// check if coordinates in bounds of board
macro_rules! in_bounds {
    ($x:expr, $y:expr) => {
        (0..8).contains(&$x) && (0..8).contains(&$y)
    };
}

// N, E, S, W
const ROOK_DIRS: [(i8, i8); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

// NE, SE, SW, NW
const BISHOP_DIRS: [(i8, i8); 4] = [(1, -1), (1, 1), (-1, 1), (-1, -1)];

// N, NE, E, SE, S, SW, W, NW
const QUEEN_DIRS: [(i8, i8); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];

// all knight landing offsets in clockwise order
const KNIGHT_DIRS: [(i8, i8); 8] = [(1, -2), (2, -1), (2, 1), (1, 2), (-1, 2), (-2, 1), (-2, -1), (-1, -2)];

/* 
Compute legal moves a pawn piece at loc can do. Adds them to the passed in legal_moves vector
*/
pub fn pawn_legal_moves(st: &State, loc:i8, legal_moves:&mut Vec<[i8; 2]>) {

    // extract x and y coords from loc
    let (x, y) = coords!(loc);

    // white pawns move up(-), black pawns move down(+)
    let direction = if st.white_turn {-1} else {1};
    let start_row = if st.white_turn {6} else {1};

    let new_y = y + direction;

    // forward movement
    if !in_bounds!(x, new_y) {
        return;
    }
    let dest = index!(x, new_y);

    if st.board[dest as usize] == 0 {
        legal_moves.push([loc, dest]);

        // if in start row, can move double
        if y == start_row {
            let dest = index!(x, y + direction*2);

            if st.board[dest as usize] == 0 {
                legal_moves.push([loc, dest]);
            }
        }
    }

    // diagonal captures
    for dx in [-1, 1] {
        let new_x = x + dx;

        if in_bounds!(new_x, new_y) {
            let dest = index!(new_x, new_y);
            let target = st.board[dest as usize];

            if (st.white_turn && target < 0) ||
            (!st.white_turn && target > 0) {
                legal_moves.push([loc, dest]);
            }
        }
    }

}

/* 
Compute legal moves a rook piece at loc_x,loc_y can do. Adds them to the passed in legal_moves vector
*/
pub fn general_continuous(st: &State, loc:i8, dir_array: &[(i8, i8)], legal_moves:&mut Vec<[i8; 2]>) {
    // rook moves up, right, down, left
    for &(x_dir, y_dir) in dir_array {
        let (mut new_x, mut new_y) = coords!(loc);
        // check each space from the current direction
        loop {
            new_x += x_dir;
            new_y += y_dir;

            if !in_bounds!(new_x, new_y) {
                break;
            }

            let dest = index!(new_x, new_y);
            let target = st.board[dest as usize];

            // can't move over piece from own side
            if (target > 0 && st.white_turn) || (target < 0 && !st.white_turn) {
                break
            }

            legal_moves.push([loc, dest]);

            // if an opposing player's piece is on this coordinate, we must stop here
            if target != 0 { break; }
        }
    }
}


pub fn rook_legal_moves(st: &State, loc: i8, legal_moves:&mut Vec<[i8; 2]>) {
    general_continuous(st, loc, &ROOK_DIRS, legal_moves)
}

pub fn bishop_legal_moves(st: &State, loc: i8, legal_moves:&mut Vec<[i8; 2]>) {
    general_continuous(st, loc, &BISHOP_DIRS, legal_moves)
}

pub fn queen_legal_moves(st: &State, loc: i8, legal_moves:&mut Vec<[i8; 2]>) {
    general_continuous(st, loc, &QUEEN_DIRS, legal_moves)
}


pub fn general_single(st: &State, loc: i8, dir_array: &[(i8, i8)], legal_moves: &mut Vec<[i8; 2]>) {

    let (x, y) = coords!(loc);

    // can only move one space in each direction
    for &(x_dir, y_dir) in dir_array {


        let new_x = x + x_dir;
        let new_y = y + y_dir;

        if !in_bounds!(new_x, new_y) {
            continue;
        }

        let dest = index!(new_x, new_y);
        let target = st.board[dest as usize];

        // can't move over piece from own side
        if (target > 0 && st.white_turn) || (target < 0 && !st.white_turn) {
            continue
        }

        legal_moves.push([loc, dest]);
    }
}

pub fn king_legal_moves(st: &State, loc: i8, legal_moves :&mut Vec<[i8; 2]>) {
    general_single(st, loc, &QUEEN_DIRS, legal_moves)
}

pub fn knight_legal_moves(st: &State, loc: i8, legal_moves: &mut Vec<[i8; 2]>) {
    general_single(st, loc, &KNIGHT_DIRS, legal_moves)
}
