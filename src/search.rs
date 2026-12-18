use std::collections::HashSet;
use std::collections::HashMap;
use std::time::Duration;
use std::time::Instant;
use crate::state::{State};

#[derive(Default)]
pub struct MinimaxResult {
    pub minimax_val: i16,
    pub action: [i8; 4],
}

/*
 * Perform iterative deepening principle variation search, returns best move it can
 * within given time limit
 */
pub fn pvs(cur_state: &State, quantum_sec: int) {
    // absolute maximum search depth
    const N: usize = 20;
    // triangular pv table
    let mut pv_array: [[i8; 4]; (N*N + N)/2] = [[-1; 4]; (N*N + N)/2];
    // array of best moves to maximum explored depth in previous iteration
    let mut prev_pv: [[i8; 4]; N] = [[-1; 4]; N];

    // deadline - 15ms grace period for unwinding recursion
    let deadline = Instant::now() + Duration::from_secs(quantum_sec) - Duration::from_millis(15);

    for i in 0..N {
        let visited: usize = 0;
    }
}

pub fn pvs_rec(st: &State, depth: i8, ply: i8, alpha: i16, beta: i16, pv_index: i16,
visited: &mut usize, deadline: std::time::Instant) -> (i16, bool) {
   
   *visited+=1;

   // check deadline every 128 states visited
   if *visited & 127 == 0 && Instant::now() > deadline {
    return (0, false)
   }

   return (0, true)
}