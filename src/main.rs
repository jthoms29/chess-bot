pub mod state;
pub mod legal_moves;
pub mod search;
pub mod play_game;
pub mod transposition;

fn main() {
    play_game::play_game();
}