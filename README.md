# CDSMR 79 — Palet en Deux-Sèvres

Application de fédération des joueurs, clubs et fédérations de palet en Deux-Sèvres : tournois, championnat, fiches clubs et joueurs. Inspiration : les plateformes du rugby (Top 14) appliquées au palet en Deux-Sèvres.

## Démarrage rapide

```bash
docker compose up --build
```

- **Web** : http://localhost:8080
- **API** : http://localhost:3000/health
- **OpenAPI** : http://localhost:3000/api-docs

## Structure du monorepo

C'est un workspace Rust :

- `rust-backend/` — API Rust (Actix-web + SQLx + PostgreSQL + utoipa/OpenAPI)
- `rust-frontend/` — Application web Rust (Dioxus → WASM, servi par nginx)
- `rust-shared/` — Types partagés entre backend et frontend (sérialisation, schémas)
- `rust-mobile/` — Application mobile (Dioxus mobile, hors workspace par défaut)
- `docs/` — Documentation de référence

## Développement local

### Prérequis

- Rust stable (voir `rust-toolchain`)
- Cible WASM : `rustup target add wasm32-unknown-unknown`
- PostgreSQL 17 (ou `docker compose up db`)

### Backend

```bash
cargo run -p palet-backend
# ou avec une URL de base de données personnalisée :
PALET__DATABASE_URL=postgres://palet:palet@localhost:5432/palet cargo run -p palet-backend
```

### Frontend (WASM)

```bash
# Build WASM
cargo build -p palet-frontend --target wasm32-unknown-unknown --release

# Servir localement (nécessite wasm-pack ou trunk)
# Avec wasm-pack :
cd rust-frontend && wasm-pack build --target web --out-name palet_frontend --out-dir ./pkg
# Puis servir le dossier avec n'importe quel serveur HTTP statique
```

### Docker

```bash
docker compose up --build
# db   : PostgreSQL 17 sur le port 5432
# api  : Backend Rust sur le port 3000
# web  : Frontend WASM + nginx sur le port 8080
```

À la **première initialisation** de la base (volume `pgdata` vide), le script
`dev-data/init-db.sh` est exécuté automatiquement par le conteneur `db`
(monté dans `/docker-entrypoint-initdb.d`) : il charge la migration baseline
`rust-backend/migrations/0001_baseline.sql` puis `dev-data/data.sql`.
Au démarrage, le backend applique les migrations SQLx (`rust-backend/migrations/`,
via `sqlx::migrate!`) : la baseline déjà chargée par le seed est marquée comme
appliquée, seules les suivantes sont jouées. Pour re-seeder from scratch :
`docker compose down -v && docker compose up`.

### Variables d'environnement (service `api`)

Copier `.env.example` en `.env` (gitignoré) : `cp .env.example .env`.

- `PALET__JWT_SECRET` — **obligatoire** en production (≥ 32 caractères,
  généré ex. via `openssl rand -hex 32`). Le backend refuse de démarrer en
  production avec le secret de dev. Aucun secret n'est commité.
- `PALET__DATABASE_URL`, `PALET__ENVIRONMENT`, `PALET__PORT`, etc. — voir
  `rust-backend/config/default.toml` (préfixe `PALET__`).

## Qualité

```bash
# Vérification de compilation
cargo check --workspace
cargo check -p palet-frontend --target wasm32-unknown-unknown

# Build
cargo build --workspace
cargo build -p palet-frontend --target wasm32-unknown-unknown --release

# Tests
cargo test --workspace

# Lint
cargo clippy --workspace
```

## Skills (bonnes pratiques)

Le dossier [`.vibe/skills/`](.vibe/skills/README.md) rassemble les compétences à
appliquer sur le projet (spec Agent Skills, découvertes automatiquement par
Mistral Vibe) : TDD en Rust/Dioxus, KISS, idiomes Rust, patterns Dioxus 0.7 et
design responsive mobile-first.

## API

L'API REST expose les ressources suivantes :

| Ressource | Endpoints |
|-----------|-----------|
| Health | `GET /health` |
| Auth | `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `GET /auth/me`, `POST /auth/logout` |
| Clubs | `GET/POST /clubs`, `GET /clubs/{id}` |
| Matchs | `GET/POST /matchs`, `GET/PUT/DELETE /matchs/{id}`, `GET /matchs/competition/{id}`, `GET /matchs/status/{status}`, `POST /matchs/{id}/start`, `POST /matchs/{id}/complete`, `POST /matchs/{id}/manche` |
| Championnats | `GET/POST /championnats`, `GET/PUT/DELETE /championnats/{id}`, `GET /championnats/league/{league_id}`, `GET /championnats/season/{season}`, `POST /championnats/{id}/start`, `POST /championnats/{id}/next-journee`, `GET/PUT /championnats/{id}/classification` |
| Ligues | `GET /leagues`, `GET /leagues/{id}` (référentiel public) ; CRUD super admin sous `/admin/leagues` |
| Divisions | `GET /divisions` (filtre `?league_id=`), `GET /divisions/{id}`, `POST/DELETE /divisions` (fédération+) ; CRUD super admin sous `/admin/divisions` |

Documentation OpenAPI interactive : `http://localhost:3000/api-docs`

> Les routes en lecture (GET) sont publiques ; les routes d'écriture exigent un
> JWT access (`Authorization: Bearer <token>`) avec le bon rôle : arbitre/admin
> pour les matchs, admin commission pour clubs/championnats/divisions.
