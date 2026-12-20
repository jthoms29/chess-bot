use crate::legal_moves::{bishop_legal_moves, king_legal_moves, knight_legal_moves, pawn_legal_moves, queen_legal_moves, rook_legal_moves};

#[derive(Clone, Copy)]
pub struct State {
    // byte representation of whole board. White pieces +, Black pieces -
    pub board: [i8; 64],
    // Boolean dictating which side's turn it is
    pub white_turn: bool,
    // -1 if black has taken out opposing king, 1 if white has, 0 if neither 
    pub victory_flag: i8,
}


// translate int identifiers to unicode characters, indexed with id+6
const PIECE_DICT: [char; 13] = [
    '♚', '♛', '♝', '♞', '♜', '♟',  
    '·', // empty at 0
    '♙', '♖', '♘', '♗', '♕', '♔',
];


impl State {
    /*
    Generate a string representation of the current state
    */
    pub fn to_string(&self) -> String {
        let mut str_rep: String = String::from("   A  B  C  D  E  F  G  H \n");
        for i in 0..64 {

            // number left and right side of board display
            if i % 8 == 0 {
                // y axis coordinates are 1-8 from bottom to top
                str_rep.push_str(&format!("{} ", 8-i/8));
            }


            let piece = PIECE_DICT[(self.board[i]+6) as usize];
            str_rep.push_str(&format!(" {} ", piece));


            // number right side of board display, newline as well
            if i % 8 == 7 {
                // y axis coordinates are 1-8 from bottom to top
                str_rep.push_str(&format!(" {}\n", 8-i/8));
            }

        }
        str_rep.push_str("   A  B  C  D  E  F  G  H \n");
    return str_rep;
    }


    /* Returns whether or not it's white's turn */
    pub fn is_white_turn(&self) -> bool {
        return self.white_turn;
    }

    /* Check if either player has won. Used in minimax search */
    pub fn victory_check(&self) -> i8 {
        return self.victory_flag;
    }

    /*
    Create a default State struct. All pieces in default position
    */
    pub fn new() -> Self {
        let mut new_state = Self {
            board: [0; 64],
            white_turn: true,
            victory_flag: 0,
        };

        // black pieces
        new_state.board[0..8].copy_from_slice(&[-2, -3, -4, -5, -6, -4, -3, -2]);
        new_state.board[8..16].fill(-1);

        // white pieces
        new_state.board[48..56].fill(1);
        new_state.board[56..64].copy_from_slice(&[2, 3, 4, 5, 6, 4, 3, 2]);
    
        new_state
    }

   

    /*
     * Estimate value based on current board state
     */
    pub fn estimate(&self) -> i16 {
        let mut minimax_val: i16 = 0;

        for i in 0..64 {
            let value = self.board[i];
            match value {
                5 => { minimax_val += 9 }, // white queen
                2 => { minimax_val += 5 }, // white rook
                4 => { minimax_val += 3 }, // white bishop
                3 => { minimax_val += 3 }, // white knight
                1 => { minimax_val += 1 }, // white pawn

                -5 => { minimax_val -= 9 }, // black queen
                -2 => { minimax_val -= 5 }, // black rook
                -4 => { minimax_val -= 3 }, // black bishop
                -3 => { minimax_val -= 3 }, // black knight
                -1 => { minimax_val -= 1 }, // black pawn
                _   => { () }
            }
        }

        // negamax, so from perspective of current player
        return if self.white_turn {
            minimax_val
        } else {
            -minimax_val
        }
    }


    /* Apply a legal move to a state
     * action - array in format [start_pos, end_pos]
     * precond - move must be legal
     * return - new state with specified move applied
     */
    pub fn action_to_state(&self, action: &[i8; 2]) -> State {

        // create a clone of current state
        let mut res = self.clone();

        // get piece positions from action array
        let start_pos = action[0] as usize;
        let end_pos = action[1] as usize;

        // move piece from starting position to ending position
        let my_piece = res.board[start_pos];
        let prior_resident = res.board[end_pos];

        res.board[end_pos] = my_piece;
        res.board[start_pos] = 0;


        // check if prior resident of end space was king. If so, set proper vicory flag
        res.victory_flag = match prior_resident {
            // white has taken out opposing king
            -6 => 1,
            // black has taken out opposing king
            6 => -1,
            // neither king has been taken
            _ => 0
        };
        // swap who's turn it is
        res.white_turn = !res.white_turn;

        res
    }


    /*
    Generate a list of legal moves that can be applied to the current state
    */
    pub fn generate_legal_moves(&self) -> Vec<[i8; 2]> {

        let mut legal_moves: Vec<[i8; 2]> = Vec::new();

        for i in 0..64 {

            let piece = self.board[i as usize];
            // only consider pieces from current player 
            if (self.white_turn && piece < 0) || (!self.white_turn && piece > 0) {
                continue;
            }

            match piece {
                -1 | 1 => pawn_legal_moves(self, i, &mut legal_moves),
                -2 | 2 => rook_legal_moves(self, i, &mut legal_moves),
                -3 | 3 => knight_legal_moves(self, i, &mut legal_moves), 
                -4 | 4 => bishop_legal_moves(self, i, &mut legal_moves),
                -5 | 5 => queen_legal_moves(self, i, &mut legal_moves),
                -6 | 6 => king_legal_moves(self, i, &mut legal_moves),
                _ => {}
            };
        }
        return legal_moves;
    }

}




