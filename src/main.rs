use std::io;

type Board = [[char; 3]; 3];
fn main() {
    print!("\x1B[2J\x1B[1;1H");
    println!("Welcome to the TIC-TAC-TOE! ");
    let mut game_arr: Board = [[' '; 3]; 3];
    let mut player1count = 0;
    let mut player2count: i32 = 0;
    let mut player_1_turn = true;
    loop {
        let player = if player_1_turn {
            "Player one"
        } else {
            "Player two"
        };
        println!("{} Please Input your box no from(1..9): ", player);
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match input.trim().parse::<u8>() {
            Ok(num) => {
                if num <= 0 || num > 9 {
                    println!("Please enter a valid number from(1..9)!");
                    continue;
                }
                let row: u8 = (num - 1) / 3;
                let col: u8 = (num - 1) % 3;
                if game_arr[row as usize][col as usize] != ' ' {
                    println!("This place is already allocated please enter another from(1..9)!");
                    continue;
                }
                let symbol = if player_1_turn { 'X' } else { 'O' };
                let count = if player_1_turn {
                    &mut player1count
                } else {
                    &mut player2count
                };
                game_arr[row as usize][col as usize] = symbol;
                *count += 1;
                let success = *count >= 3 && check_success(&game_arr, row, col, symbol);
                if success {
                    print!("\x1B[2J\x1B[1;1H");
                    print_arr(&game_arr);
                    println!("{} is ther Winner", player);
                    break;
                }
            }
            Err(_) => {
                println!("Please enter a valid number from(1..9)!");
                continue;
            }
        }
        player_1_turn = !player_1_turn;
        print!("\x1B[2J\x1B[1;1H");
        print_arr(&game_arr);
        if player1count + player2count == 9 {
            println!("It’s a Draw!");
            break;
        }
    }
}

fn check_success(arr: &Board, row: u8, col: u8, ch: char) -> bool {
    let r = row as usize;
    let c = col as usize;

    if arr[r].iter().all(|&cell| cell == ch) {
        return true;
    }

    if (0..3).all(|i| arr[i][c] == ch) {
        return true;
    }

    if r == c && (0..3).all(|i| arr[i][i] == ch) {
        return true;
    }

    if r + c == 2 && (0..3).all(|i| arr[i][2 - i] == ch) {
        return true;
    }
    false
}

fn print_arr(arr: &Board) {
    println!("\nCurrent Board:");
    for i in 0..3 {
        for j in 0..3 {
            let symbol = if arr[i][j] == 'a' { ' ' } else { arr[i][j] };
            print!(" {} ", symbol);

            if j < 2 {
                print!("|");
            }
        }
        println!();

        if i < 2 {
            println!("-----------");
        }
    }
    println!();
}
