use std::time::Duration;
use std::time::Instant;
use crate::state::{State};
use crate::transposition::{TranspositionTable, Bound};


/*
 * Perform iterative deepening principle variation search, returns best move it can
 * within given time limit
 */
pub fn pvs(cur_state: &State, quantum_sec: u64, transposition: &mut TranspositionTable) -> ([i8; 2], usize, usize) {
    // absolute maximum search depth
    const N: usize = 20;
    // triangular pv table
    let mut pv_array: [[i8; 2]; (N*N + N)/2] = [[-1; 2]; (N*N + N)/2];
    // array of best moves to maximum explored depth in previous iteration
    let mut prev_pv: [[i8; 2]; N] = [[-1; 2]; N];

    // deadline - 15ms grace period for unwinding recursion
    let deadline = Instant::now() + Duration::from_secs(quantum_sec) - Duration::from_millis(15);

    let mut max_depth: usize = 0;
    let mut visited: usize = 0;

    transposition.age += 1;
    for i in 0..N {
        let found: bool;
        (_, found) = pvs_rec(&cur_state, i as i8, 0, -4000, 4000, &mut visited, &mut pv_array, 0, &mut prev_pv, deadline, transposition);

        // ran out of time. Return current best move
        if !found {
            break;
        }
        // store first row of pv_table from prev iteration - these are the best moves at each ply
        prev_pv.copy_from_slice(&pv_array[..N]);
        max_depth = i;
    }

    return (prev_pv[0], visited, max_depth);
}

pub fn pvs_rec(st: &State, depth: i8, ply: i8, mut alpha: i16, beta: i16,
visited: &mut usize, pv_array: &mut [[i8; 2]], pv_index: usize, prev_pv: &mut [[i8; 2]], 
deadline: std::time::Instant, transposition: &mut TranspositionTable) -> (i16, bool) {
    const N: usize = 20;

    *visited+=1;

    // check deadline every 128 states visited
    if *visited & 127 == 0 && Instant::now() > deadline {
    return (0, false)
    }

    // check if player has won
    if st.victory_flag != 0 {
        if (st.white_turn && st.victory_flag == 1) || (!st.white_turn && st.victory_flag == -1) {
            return (2000, true)
        }
        return (-2000, true)
    }

    // can't search deeper, return estimate of current board val
    if depth == 0 {
        return (st.estimate(), true)
    }


    let mut priority_move = [-1, 1];

    // first of all, check if this state has already been reached in transposition table
    if let Some(entry) = transposition.retrieve(st) {
        priority_move = entry.best_move;
        if entry.depth >= depth {
            match entry.bound {
                Bound::Exact => return (entry.score, true),
                Bound::Lower if entry.score >= beta => return (entry.score, true),
                Bound::Upper if entry.score <= alpha => return (entry.score, true),
                _ => {}
            }
        }
    }



    let mut moves = st.generate_legal_moves();

    pv_array[pv_index] = [-1, -1]; //no pv yet
    let pv_next  = pv_index + N - (ply as usize); // index of next level in pv table

    
    // Best move for this state couldn't be retrieved from transposition table
    if priority_move == [-1, -1] {
        priority_move = prev_pv[ply as usize];
    }

    // choose either the best move from the transposition table or from the previous
    // IDS iteration first
    if priority_move != [-1, -1] {
        for i in 0..moves.len() {
            if moves[i] == prev_pv[ply as usize] {
                moves.swap(0, i);
                break;
            }
        }
    }


    let original_alpha = alpha;
    let mut best_val = i16::MIN;
    let mut best_move = [-1, -1];

    for i in 0..moves.len() {
        let res = st.action_to_state(&moves[i]);

        let mut cur_val: i16;
        let mut completed: bool;

        // full search for first move
        if i == 0 {
            (cur_val, completed) = pvs_rec(&res, depth-1, ply+1, -beta, -alpha, visited, pv_array, pv_next, prev_pv, deadline, transposition);
            cur_val = -cur_val;
        }
        // null window search for everything else
        else {

            (cur_val, completed) = pvs_rec(&res, depth-1, ply+1,-alpha-1, -alpha, visited, pv_array, pv_next, prev_pv, deadline, transposition);
            cur_val = -cur_val;

            // timeout
            if !completed {
                return (0, false);
            }

            // check if within a/b bounds. If so, need to do full search to see how much alpha improved
            if cur_val > alpha && cur_val < beta {
                (cur_val, completed) = pvs_rec(&res, depth-1, ply+1, -beta, -alpha, visited, pv_array, pv_next, prev_pv, deadline, transposition);
                cur_val = -cur_val;
            }
        }

        // timeout
        if !completed {
            return (0, false);
        }

        if cur_val > best_val {
            best_val = cur_val;
            best_move = moves[i];
        }


        if cur_val > alpha {
            alpha = cur_val;
            pv_array[pv_index] =  moves[i];
            // copy next moves from lower level onto this one to get list of best moves to end
            pv_array.copy_within(pv_next..pv_next + N - ply as usize -1, pv_index+1)
        }

        if alpha >= beta {
            break;
        }


    }

    // score is at least alpha
    let bound = if alpha >= beta {
        Bound::Lower

    // score is at most original_alpha, wasn't improved
    } else if alpha <= original_alpha {
        Bound::Upper

    // search completed, this is the exact score
    } else {
        Bound::Exact
    };

    transposition.insert(st, alpha, depth, bound, best_move);

    return (alpha, true);
}