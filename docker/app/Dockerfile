# Image du meme coeur hexagonal, adapters Laravel for Rust.
#
# Deux etages de construction : Node pour les assets Inertia, Rust pour le
# binaire. Contrairement a la version Go, l'image finale n'est pas `scratch` :
# le binaire lie la libc, et il doit en plus servir les assets construits et
# porter les certificats pour TLS.
#
# Construire (depuis la racine du projet) :
#   docker build -f docker/app/Dockerfile -t poc-hexa-laravel-rust .
#
# Adapter entrant console (meme binaire, memes ports entrants) :
#   docker run -i --rm poc-hexa-laravel-rust app booking:expire-pending

FROM node:24-bookworm-slim AS assets

WORKDIR /src

COPY package.json package-lock.json ./
RUN npm ci

COPY tsconfig.json vite.config.ts ./
COPY resources ./resources
RUN npm run build

FROM rust:1-bookworm AS build

WORKDIR /src

# Les migrations et le schema sont compiles DANS le binaire (voir
# `laravel::db::migrations!`), donc `migrate` tourne sur un serveur qui n'a pas
# les sources.
COPY Cargo.toml Cargo.lock build.rs ./
COPY crates ./crates
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views

# Les assets doivent etre la avant la compilation : le binaire lit le manifeste
# de Vite au demarrage, hors mode debug.
COPY --from=assets /src/public ./public

RUN cargo build --release --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=build /src/target/release/poc-hexa-laravel-rust /usr/local/bin/app
COPY --from=build /src/public ./public
COPY --from=build /src/resources/views ./resources/views

EXPOSE 8080

ENTRYPOINT ["app"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8080"]
