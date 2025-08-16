use std::io;

fn main() {
    let mut board = [' '; 9]; // plateau 3x3
    let mut player = 'X';

    loop {
        print_board(&board);
        println!("Joueur {}, choisis une case (1-9): ", player);

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let pos: usize = match input.trim().parse() {
            Ok(num) if num >= 1 && num <= 9 => num - 1,
            _ => {
                println!("Entrée invalide !");
                continue;
            }
        };

        if board[pos] != ' ' {
            println!("Case déjà occupée !");
            continue;
        }

        board[pos] = player;

        if check_winner(&board, player) {
            print_board(&board);
            println!("Joueur {} a gagné !", player);
            break;
        }

        if !board.contains(&' ') {
            print_board(&board);
            println!("Égalité !");
            break;
        }

        // changer de joueur
        player = if player == 'X' { 'O' } else { 'X' };
    }
}

fn print_board(board: &[char; 9]) {
    println!();
    for i in 0..9 {
        print!(" {} ", board[i]);
        if i % 3 != 2 {
            print!("|");
        } else if i != 8 {
            println!("\n---+---+---");
        } else {
            println!();
        }
    }
    println!();
}

fn check_winner(board: &[char; 9], player: char) -> bool {
    let wins = [
        [0,1,2],[3,4,5],[6,7,8], // lignes
        [0,3,6],[1,4,7],[2,5,8], // colonnes
        [0,4,8],[2,4,6],         // diagonales
    ];

    for line in wins {
        if board[line[0]] == player && board[line[1]] == player && board[line[2]] == player {
            return true;
        }
    }
    false
}
