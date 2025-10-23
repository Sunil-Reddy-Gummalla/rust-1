use std::io;

fn main() {
    println!("Welcome to the TIC-TAC-TOE! ");
    let mut game_arr = [['a'; 3]; 3];
    let mut player1count = 0;
    let mut player2count: i32 = 0;
    'outer: loop {
        'player_1: loop {
            println!("Player 1 Please Input your box no from(1..9): .");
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
                    if game_arr[row as usize][col as usize] != 'a' {
                        println!(
                            "This place is already allocated please enter another from(1..9)!"
                        );
                        continue;
                    }
                    game_arr[row as usize][col as usize] = 'X';
                    player1count += 1;
                    if player1count >= 3 {
                        let sucess = check_sucess(&game_arr, row, col, 'X');
                        if sucess {
                            println!("player one is ther Winner");
                            break 'outer;
                        }
                    }
                    break 'player_1;
                }
                Err(_) => {
                    println!("Please enter a valid number from(1..9)!");
                    continue;
                }
            }
        }
        print_arr(&game_arr);
        if player1count == 5 {
            println!("It seems a Draw!!");
            break 'outer;
        }
        'player_2: loop {
            println!("Player 2 Please Input your box no from(1..9): .");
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
                    if game_arr[row as usize][col as usize] != 'a' {
                        println!(
                            "This place is already allocated please enter another from(1..9)!"
                        );
                        continue;
                    }
                    game_arr[row as usize][col as usize] = 'O';
                    player2count += 1;
                    if player2count >= 3 {
                        let sucess = check_sucess(&game_arr, row, col, 'X');
                        if sucess {
                            println!("player two is ther Winner");
                            break 'outer;
                        }
                    }
                    break 'player_2;
                }
                Err(_) => {
                    println!("Please enter a valid number from(1..9)!");
                    continue;
                }
            };
        }
        print_arr(&game_arr);
    }
}

fn check_sucess(arr: &[[char; 3]; 3], row: u8, col: u8, ch: char) -> bool {
    println!("Checking Sucess:  {:?} {} {} {}", arr, row, col, ch);
    let mut success = false;
    //check row
    for i in 0..3 {
        if arr[row as usize][i] != ch {
            break;
        }
        if i == 2 {
            success = true;
            println!("Sucess at row {}, for char {}", row, ch);
            break;
        }
    }
    //check col
    for i in 0..3 {
        if arr[i][col as usize] != ch {
            break;
        }
        if i == 2 {
            success = true;
            println!("Sucess at col {}, for char {}", col, ch);
            break;
        }
    }
    println!("{}", success);
    //check diagonal
    if row == col {
        for i in 0..3 {
            if arr[i][i] != ch {
                break;
            }
            if i == 2 {
                success = true;
                println!("Sucess at diagonal for char {}", ch);
                break;
            }
        }
    }
    if row == 2 && col == 0 || row == 0 && col == 2 || row == 1 && col == 1 {
        for i in 0..3 {
            if arr[i][2-i] != ch {
                break;
            }
            if i == 2 {
                success = true;
                println!("Sucess at diagonal for char {}", ch);
                break;
            }
        }
    }
    success
}

fn print_arr(arr: &[[char; 3]; 3]) {
    println!();
    for i in 0..3 {
        for j in 0..3 {
            print!(" {} ", arr[i][j]);
        }
        println!();
    }
    println!();
}
