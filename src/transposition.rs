use crate::state::State;


const TT_SIZE: usize = 1 << 22;

#[derive(Clone, Copy)]
pub enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone)]
pub struct TableEntry {
    pub hash: u64,
    pub score: i16,
    pub depth: i8,
    pub bound: Bound,
    pub best_move: [i8; 2],
    pub age: u16,
}

impl TableEntry {
    pub const EMPTY: Self = Self {
        hash: 0,
        score: 0,
        depth: -1,
        bound: Bound::Exact,
        best_move: [-1, -1],
        age: 0,
    };
}

pub struct TranspositionTable {
    entries: Vec<TableEntry>,
    pub age: u16,
}

impl TranspositionTable {
    pub fn new() -> Self {
        Self {
            entries: vec![TableEntry::EMPTY; TT_SIZE],
            age: 0,
        }
    }

    
    pub fn insert(&mut self, st: &State, score: i16, depth: i8, bound: Bound, best_move: [i8; 2]) {

        let hsh = hash(st);
        // index modulo size of table. ONLY WORKS IF TABLE POWER OF 2!
        let idx = hsh as usize & (self.entries.len() -1); 
        let entry = &mut self.entries[idx];

        // only replace if new entry at least as deep or newer
        // want greater remaining depth, means estimated value comes from lower
        if entry.depth > depth && entry.age == self.age {
            return;
        }

        *entry = TableEntry {
            hash: hsh,
            score: score,
            depth: depth,
            bound: bound,
            best_move: best_move,
            age: self.age,
        };
    }



    /*
     * Retrieve table entry for given state
     * returns - none if doesn't exist, entry if it does
     */ 
    pub fn retrieve(&mut self, st: &State) -> Option<&TableEntry> {
        
        let hsh = hash(st);
        let idx = hsh as usize & (self.entries.len() -1);

        let entry = &self.entries[idx];
        if entry.hash != hsh {
            return None;
        }

        return Some(entry);
    }

}


/*
 * Get zobrist hash from state struct
 * returns - u64 zobrist hash based on state
 */
pub fn hash(st: &State) -> u64 {
    let mut hash = 0u64;

    for i in 0..64 {
        hash ^= ZOBRIST[(st.board[i]+6) as usize][i];
    }

    if !st.white_turn {
        hash ^= TURN;
    }
    hash
}


pub static ZOBRIST: [[u64; 64]; 13] = generate_zobrist_numbers();
pub static TURN: u64 = splitmix64(&mut 11357558u64);
/*
 * Generate zobrist numbers for each piece at each board position
 * returns - zobrist table, indexed with [piece_id+6][board_idx]
 */
const fn generate_zobrist_numbers() -> [[u64; 64]; 13] {
    let mut table = [[0u64; 64]; 13];
    let mut seed = 11357558u64;

    let mut piece = 0;
    while piece < 13 {

        // skip middle index
        if piece == 6 {
            piece+=1
        }

        let mut idx = 0;

        while idx < 64 {
            table[piece][idx] = splitmix64(&mut seed);
            idx += 1
        }
        piece += 1
    }
    table
}

/*
 * Pseudo-random number generator, used to make zobrist numbers
 * seed - any 64 bit int
 * return - psuedo-random u64
 */
const fn splitmix64(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);

    let mut z = *seed;

    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    
    z ^ (z >> 31)


}
