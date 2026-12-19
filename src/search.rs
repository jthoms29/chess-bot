use std::time::Duration;
use std::time::Instant;
use crate::state::{State};


/*
 * Perform iterative deepening principle variation search, returns best move it can
 * within given time limit
 */
pub fn pvs(cur_state: &State, quantum_sec: u64) {
    // absolute maximum search depth
    const N: usize = 20;
    // triangular pv table
    let mut pv_array: [[i8; 2]; (N*N + N)/2] = [[-1; 2]; (N*N + N)/2];
    // array of best moves to maximum explored depth in previous iteration
    let mut prev_pv: [[i8; 2]; N] = [[-1; 2]; N];

    // deadline - 15ms grace period for unwinding recursion
    let deadline = Instant::now() + Duration::from_secs(quantum_sec) - Duration::from_millis(15);

    for i in 0..N {
        let visited: usize = 0;
    }
}

pub fn pvs_rec(st: &State, depth: i8, ply: i8, mut alpha: i16, mut beta: i16,
visited: &mut usize, pv_array: &mut [[i8; 2]], pv_index: usize, prev_pv: &mut [[i8; 2]], deadline: std::time::Instant) -> (i16, bool) {
    const N: usize = 20;

    *visited+=1;

    // check deadline every 128 states visited
    if *visited & 127 == 0 && Instant::now() > deadline {
    return (0, false)
    }

    // check if player has won
    if st.victory_flag != 0 {
        if (st.white_turn && st.victory_flag == 1) || (!st.white_turn && st.victory_flag == -1) {
            return (200, true)
        }
        return (-200, true)
    }

    // can't search deeper, return estimate of current board val
    if depth == 0 {
    return (st.estimate(), true)
    }

    let mut moves = st.generate_legal_moves();

    pv_array[pv_index] = [-1, -1]; //no pv yet
    let pv_next  = pv_index + N - (ply as usize); // index of next level in pv table

    // put best move first
    if prev_pv[ply as usize] != [-1, -1] {
        for i in 0..moves.len() {
            if moves[i] == prev_pv[ply as usize] {
                moves.swap(0, i);
                break;
            }
        }
    }

    for i in 0..moves.len() {
        let res = st.action_to_state(&moves[i]);

        let mut cur_val: i16;
        let completed: bool;

        // full search for first move
        if i == 0 {
            (cur_val, completed) = pvs_rec(&res, depth-1, ply+1, -beta, -alpha, visited, pv_array, pv_next, prev_pv, deadline);
            cur_val = -cur_val;
        }
        // null window search for everything else
        else {

            (cur_val, completed) = pvs_rec(&res, depth-1, ply+1,-alpha-1, -alpha, visited, pv_array, pv_next, prev_pv, deadline);
            cur_val = -cur_val;

            // timeout
            if !completed {
                return (0, false);
            }

            // check if within a/b bounds. If so, need to do full search to see how much alpha improved
            if cur_val > alpha && cur_val < beta {
                (cur_val, completed) = pvs_rec(&res, depth-1, ply+1, -beta, -alpha, visited, pv_array, pv_next, prev_pv, deadline);
                cur_val = -cur_val;
            }
        }

        // timeout
        if !completed {
            return (0, false);
        }
        if cur_val > alpha {
            alpha = cur_val;
            pv_array[pv_index] =  moves[i]
        }

        if alpha >= beta {
            break;
        }

        return (alpha, true);

    }



   

   return (0, true)
}