# ---------- Build stage ----------
FROM rust:1.94 AS builder

WORKDIR /app

# Copier les fichiers Cargo
COPY Cargo.toml Cargo.lock ./

# Copier le code source
COPY src ./src
COPY examples ./examples

# Compiler en mode release
RUN cargo build --release

# ---------- Runtime stage ----------
FROM debian:bookworm-slim

WORKDIR /app

# Copier uniquement le binaire compilé
COPY --from=builder /app/target/release/cyberchef-rs /usr/local/bin/cyberchef-rs

# Copier les fichiers d'exemple (pour les commandes extract, stats, entropy)
COPY examples ./examples

ENTRYPOINT ["cyberchef-rs"]