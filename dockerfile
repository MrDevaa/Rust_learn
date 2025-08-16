# --------------------
# Étape 1 : Build
# --------------------
FROM rust:1.77 as builder
WORKDIR /usr/src/app

# Copier les fichiers de dépendances pour build plus rapide
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch

# Copier le code source
COPY src ./src

# Build release
RUN cargo build --release

# --------------------
# Étape 2 : Image finale
# --------------------
FROM debian:buster-slim
WORKDIR /usr/src/app

# Copier le binaire depuis l'étape builder
COPY --from=builder /usr/src/app/target/release/todo_api .

# Définir la commande par défaut
CMD ["./todo_api"]
