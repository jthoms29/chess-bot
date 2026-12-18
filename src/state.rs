use std::collections::HashMap;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use crate::legal_moves;

#[derive(Clone, Copy)]
pub struct State {
    // byte representation of whole board. White pieces +, Black pieces -
    board: [i8; 64],
    // Boolean dictating which side's turn it is
    white_turn: bool,
    // -1 if black has taken out opposing king, 1 if white has, 0 if neither 
    victory_flag: i8,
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
                str_rep.push_str(&format!("{}\n", 8-i/8));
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
        return minimax_val;
    }


    pub fn action_to_state(&mut self, action: &[i8; 4]) {

        // get piece positions from action array
        let start_x = action[0];
        let start_y = action[1];
        let end_x = action[2];
        let end_y = action[3];

        // get the current player's hashmap. Mutable borrow, so done in block
        {
            let cur_player: &mut HashMap<(i8, i8), char> = match self.white_turn {
                true => { &mut self.white },
                false => { &mut self.black },
            };

            // move piece from starting position to ending position
            let piece: char = cur_player.remove(&(start_x, start_y)).expect("piece not in hashmap");
            cur_player.insert((end_x, end_y), piece);
        }

        // second block, check if opposing player has piece in end_pos. Remove if so 
        {
            let opp_player: &mut HashMap<(i8, i8), char> = match self.white_turn {
                false => { &mut self.white },
                true => { &mut self.black },
            };
            //remove if possible
            let opp_piece = opp_player.remove(&(end_x, end_y));
            match opp_piece {
                Some(x) => {
                    /* If a piece did exist at this spot, check if it was a king and set state's victory flag accordingly */
                    self.victory_flag = match x {
                        // white has taken out opposing king
                        '♚' => 1,
                        // black has taken out opposing king
                        '♔' => -1,
                        // neither has taken out a king, victory flag remains unset
                        _ => 0
                    }
                }
                // wasn't a king, do nothing
                _ => (),
            }
        }
        // swap who's turn it is
        self.white_turn = !self.white_turn;

    }

    /*
    Creates a copy of this state
    */
    pub fn clone(&self) -> Self {
        let mut new_state: State = State::new();
        new_state.white = self.white.clone();
        new_state.black = self.black.clone();
        new_state.victory_flag = self.victory_flag;
        new_state.white_turn = self.white_turn;

        return new_state;
    }
    /*
    Generate a list of legal moves that can be applied to the current state
    */
    pub fn generate_legal_moves(&self) -> HashSet<[i8; 4]> {

        let mut legal_moves: HashSet<[i8; 4]> = HashSet::new();

        /* Get the piece positions for the current player and the opposing player */
        let cur_player = if self.white_turn {
            &self.white
        } else {
            &self.black
        };

        let opp_player = if self.white_turn {
            &self.black
        } else {
            &self.white
        };

        for (&key, value) in cur_player {

            let loc_x = key.0;
            let loc_y = key.1;

            // put all legal moves for current board state in legal_moves vector
            match value {
                '♛' | '♕' => {
                    legal_moves::queen_legal_moves(loc_x, loc_y, &cur_player, &opp_player, &mut legal_moves);
                }
                '♚' | '♔' => {
                    legal_moves::king_legal_moves(loc_x, loc_y, &cur_player, &mut legal_moves);
                },
                '♜' | '♖' => {
                    legal_moves::rook_legal_moves(loc_x, loc_y, &cur_player, &opp_player, &mut legal_moves);
                },
                '♝' | '♗' => {
                    legal_moves::bishop_legal_moves(loc_x, loc_y, &cur_player, &opp_player, &mut legal_moves);
                },
                '♞' | '♘' => {
                    legal_moves::knight_legal_moves(loc_x, loc_y, &cur_player, &mut legal_moves);
                }
                '♟' | '♙' => {
                    legal_moves::pawn_legal_moves(self.white_turn, loc_x, loc_y, &cur_player, &opp_player, &mut legal_moves);
                }
                _ => ()
            }
        }

            return legal_moves;
    }


}


impl Hash for State {
    fn hash<H: Hasher>(&self, s: &mut H) {
        let mut items1: Vec<_> = self.white.iter().collect();
        items1.sort_by_key(|(k,_)| **k);
        for (k,v) in items1 {
            k.hash(s);
            v.hash(s);
        }

        let mut items2: Vec<_> = self.black.iter().collect();
        items2.sort_by_key(|(k,_)| **k);
        for (k,v) in items2 {
            k.hash(s);
            v.hash(s);
        }
    }
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.white == other.white && self.black == other.black
    }
}
impl Eq for State {}


