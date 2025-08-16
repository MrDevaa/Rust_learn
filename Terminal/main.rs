use std::io::{self, Write};
use std::process::Command;

fn main() {
    println!("Bienvenue dans mon mini-terminal Rust !");
    println!("Tape 'exit' pour quitter.");

    loop {
        print!("rust-shell> ");
        io::stdout().flush().unwrap(); // Pour afficher le prompt

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") {
            println!("Au revoir !");
            break;
        }

        // Séparer la commande et ses arguments
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let command = parts[0];
        let args = &parts[1..];

        // Exécuter la commande
        match Command::new(command).args(args).spawn() {
            Ok(mut child) => { child.wait().unwrap(); },
            Err(e) => println!("Erreur: {}", e),
        }
    }
}
