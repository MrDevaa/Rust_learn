use std::io;
use rand::Rng; // pour générer des nombres aléatoires
use std::cmp::Ordering;

fn main() {
    println!("Bienvenue dans Guess the Number !");
    println!("J'ai choisi un nombre entre 1 et 100. Essaie de le deviner.");

    // Générer un nombre aléatoire entre 1 et 100
    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Entre ton nombre :");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Erreur lors de la lecture");

        // Convertir la saisie en nombre
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Entrée invalide, entre un nombre !");
                continue;
            }
        };

        // Comparer la devinette avec le nombre secret
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Trop petit !"),
            Ordering::Greater => println!("Trop grand !"),
            Ordering::Equal => {
                println!("Bravo ! Tu as deviné le nombre !");
                break;
            }
        }
    }
}
