# Tic-Tac-Toe in Rust

This is a simple command-line Tic-Tac-Toe game implemented in Rust.

## Description

A two-player game where players take turns marking spaces in a 3x3 grid. The player who succeeds in placing three of their marks in a horizontal, vertical, or diagonal row wins the game.

## How to Run

1.  **Prerequisites:** Make sure you have Rust installed. If not, you can install it from [rust-lang.org](https://www.rust-lang.org/).
2.  **Clone the repository (or download the files).**
3.  **Navigate to the project directory:**
    ```bash
    cd rust-1
    ```
4.  **Run the game:**
    ```bash
    cargo run
    ```

## How to Play

1.  The game will prompt "Player one" to enter a number from 1 to 9.
2.  The numbers correspond to the cells on the board as follows:

    ```
     1 | 2 | 3
    -----------
     4 | 5 | 6
    -----------
     7 | 8 | 9
    ```

3.  Player one and Player two will take turns entering a number to place their 'X' and 'O' respectively.
4.  The game ends when one player wins or when the board is full, resulting in a draw.