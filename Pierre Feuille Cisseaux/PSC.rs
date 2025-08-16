use std::io;
use rand::Rng;

fn main() {
    println!("Bienvenue dans Pierre-Feuille-Ciseaux !");
    println!("Tu joues contre l'ordinateur.");
    println!("Choisis : pierre, feuille ou ciseaux");

    let mut player_score = 0;
    let mut computer_score = 0;
    let rounds = 5; // nombre de tours

    for round in 1..=rounds {
        println!("\nTour {}/{}", round, rounds);
        println!("Entre ton choix :");

        let mut player_choice = String::new();
        io::stdin().read_line(&mut player_choice).unwrap();
        let player_choice = player_choice.trim().to_lowercase();

        if !["pierre", "feuille", "ciseaux"].contains(&player_choice.as_str()) {
            println!("Choix invalide ! Essaie encore.");
            continue;
        }

        let computer_choice = match rand::thread_rng().gen_range(0..3) {
            0 => "pierre",
            1 => "feuille",
            _ => "ciseaux",
        };

        println!("Ordinateur : {}", computer_choice);

        match determine_winner(&player_choice, computer_choice) {
            1 => {
                println!("Tu gagnes ce tour !");
                player_score += 1;
            }
            -1 => {
                println!("L'ordinateur gagne ce tour !");
                computer_score += 1;
            }
            _ => println!("Égalité ce tour."),
        }

        println!("Score : Toi {} - {} Ordinateur", player_score, computer_score);
    }

    println!("\n=== Résultat final ===");
    if player_score > computer_score {
        println!("Bravo, tu as gagné !");
    } else if computer_score > player_score {
        println!("L'ordinateur a gagné !");
    } else {
        println!("Égalité !");
    }
}

// Fonction pour déterminer le gagnant
// Retourne : 1 si joueur gagne, -1 si ordinateur gagne, 0 si égalité
fn determine_winner(player: &str, computer: &str) -> i32 {
    if player == computer {
        0
    } else if (player == "pierre" && computer == "ciseaux")
           || (player == "feuille" && computer == "pierre")
           || (player == "ciseaux" && computer == "feuille") {
        1
    } else {
        -1
    }
}
