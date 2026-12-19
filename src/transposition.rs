
/*
 * Generate zobrist numbers for each piece at each board position
 * returns - zobrist table, indexed with [board_idx][piece_id+6]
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