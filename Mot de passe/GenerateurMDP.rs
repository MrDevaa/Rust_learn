use rand::Rng;
use std::io;

fn main() {
    println!("Bienvenue dans le générateur de mots de passe !");
    println!("Quelle longueur de mot de passe veux-tu ?");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let length: usize = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Entrée invalide, nombre attendu.");
            return;
        }
    };

    let password = generate_password(length);
    println!("Voici ton mot de passe : {}", password);
}

fn generate_password(length: usize) -> String {
    // Ensemble de caractères possibles
    let charset = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                    abcdefghijklmnopqrstuvwxyz\
                    0123456789!@#$%^&*()-_=+[]{}";

    let mut rng = rand::thread_rng();
    let password: String = (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..charset.len());
            charset[idx] as char
        })
        .collect();

    password
}
