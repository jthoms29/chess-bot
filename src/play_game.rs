use regex::Regex;
use crate::state::{State};
use crate::search::{pvs};
use crate::transposition::TranspositionTable;
use crate::{index, transposition};
use std::{thread, time, io::Write, io::stdin, io::stdout};
/*
 * Get an input from the player. This function ensures that the move the user gives as input is legal
 */
pub fn get_player_input(legal_moves: &Vec<[i8; 2]>) -> [i8; 2] {

    let mut input = String::new();

    let re = Regex::new("[a-h][1-8] to [a-h][1-8]").unwrap();
    loop {
        input.clear();
        
        print!("Input a move: ");
        stdout().flush().unwrap();

        // read until newline, not incluing
        stdin().read_line(&mut input).unwrap();
        let lower = input.trim().to_lowercase();
        // make sure input move is valid

        if !re.is_match(&lower) {
            println!("Invalid command format. Should to of form 'xy to xy'");
            continue;
        }

        let action = translate_player_input(&lower);
        if !legal_moves.contains(&action) {
            println!("Illegal move. Try again.");
            continue;
        }

        return action;
    }
}

pub fn translate_player_input(input: &String) -> [i8; 2] {

    let mut action: [i8; 2] = [0; 2];
    let parts: Vec<char> = input.chars().collect();

    // translation of coordinates to piece indices
    let x1  = (parts[0] as i8) - 97;
    // converting number character to actual number, then 
    // converting to index
    let y1 = (8 - (parts[1] as i8 - 48)).abs();

    action[0] = index!(x1, y1);

    let x2 = (parts[6] as i8) - 97;
    let y2 = (8 - (parts[7] as i8 - 48)).abs();

    action[1] = index!(x2, y2);

    return action;
}



pub fn player_turn(cur_state: &State) -> [i8; 2] {
    let legal_moves: Vec<[i8; 2]> = cur_state.generate_legal_moves();
    return get_player_input(&legal_moves);
}

pub fn comp_turn(cur_state: &State, transposition: &mut TranspositionTable) -> ([i8; 2], usize, usize) {
    return pvs(cur_state, 15, transposition);
}

// render loading animation while waiting for search result
pub fn loading_animation(search: &thread::ScopedJoinHandle<([i8; 2], usize, usize)>) {
    let animation = ['|', '/', '-', '\\'];
    let mut i = 0;

    while !search.is_finished() {
        print!("\rThinking {}", animation[i % 4]);
        stdout().flush().unwrap();
        thread::sleep(time::Duration::from_millis(250));
        i+=1;
    }
    print!("\r\n");
}


pub fn play_game() {
    /* Create the initial state */
    let mut state = State::new();

    // create transposition table
    let mut transposition = TranspositionTable::new();

    let player: bool;

    let mut input: String = String::new();
    loop {
        print!("White or black?: ");
        stdout().flush().unwrap();

        stdin().read_line(&mut input).unwrap();
        input = input.trim().to_lowercase();

        if input == "white" {
            player = true;
            break;
        }

        else if input == "black" {
            player = false;
            break;
        }
        println!("Invalid input.")
    }

    while state.victory_check() == 0 {

        if player == state.white_turn {

            // print representation of current board
            println!("{}", state.to_string());

            let action = player_turn(&mut state);
            state = state.action_to_state(&action);

            // print board representation after their curn
            println!("{}", state.to_string());
        }

        // computer turn
        else {
            // need to give searcher thread own copy
            let clone = state.clone();
            let result = thread::scope(|s| { 
                let search_thread = s.spawn(|| {
                    comp_turn(&clone, &mut transposition)
                });

                loading_animation(&search_thread);

                search_thread.join().unwrap()
            });

            state = state.action_to_state(&result.0);
            println!("Nodes visited: {}, Max depth {}", result.1, result.2);

        }
    }

    if state.victory_check() == 1 {
        println!("White wins.")
    }
    else {
        println!("Black wins.")
    }
}
