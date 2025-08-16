use std::io;

fn main() {
    println!("Bienvenue dans la calculatrice Rust !");
    println!("Tu peux faire : +, -, *, /");
    
    loop {
        println!("\nEntrez l'expression (ex: 5 + 3) ou 'q' pour quitter :");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.eq_ignore_ascii_case("q") {
            println!("Au revoir !");
            break;
        }

        let tokens: Vec<&str> = input.split_whitespace().collect();
        if tokens.len() != 3 {
            println!("Format invalide. Exemple : 5 + 3");
            continue;
        }

        let num1: f64 = match tokens[0].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Nombre invalide : {}", tokens[0]);
                continue;
            }
        };

        let op = tokens[1];

        let num2: f64 = match tokens[2].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Nombre invalide : {}", tokens[2]);
                continue;
            }
        };

        let result = match op {
            "+" => num1 + num2,
            "-" => num1 - num2,
            "*" => num1 * num2,
            "/" => {
                if num2 == 0.0 {
                    println!("Erreur : division par zéro !");
                    continue;
                }
                num1 / num2
            }
            _ => {
                println!("Opérateur inconnu : {}", op);
                continue;
            }
        };

        println!("Résultat : {}", result);
    }
}
