#!/bin/bash
# Déploie l'environnement dev sur le serveur depuis les images publiées par la CI
# sur le registry custom (job docker-dev de .github/workflows/rust-ci.yml).
#
#   ./scripts/deploy-dev.sh                          -> déploie le tag "dev" (dernier push CI)
#   ./scripts/deploy-dev.sh --no-data                -> supprime aussi le volume pgdata :
#                                                       la base repart à vide (schéma +
#                                                       super admin par défaut, appliqués
#                                                       par les migrations SQLx du backend ;
#                                                       aucune donnée de démo dev-data)
#   IMAGE_TAG=dev-<sha> ./scripts/deploy-dev.sh      -> déploie un tag précis
#
# Données : par défaut, le volume pgdata est CONSERVÉ (les données existantes
# persistent d'un déploiement à l'autre). Avec --no-data, le volume est
# supprimé et la base repart à vide. Dans les deux cas, docker-compose.dev.yml
# ne monte aucun seed (dev-data, init-db.sh) : seul le compte super admin par
# défaut (migration 0011_seed_superadmin.sql) est inséré, par le backend au
# démarrage.
#
# Prérequis : docker + plugin compose v2, et un clone du dépôt sur le serveur
# (le script s'exécute depuis la racine du dépôt).
#
# Credentials du registry : variables d'environnement DOCKER_REGISTRY,
# DOCKER_LOGIN_USER, DOCKER_LOGIN_PASS, ou fichier .env.deploy à la racine
# du dépôt (ignoré par git, voir .gitignore) :
#   DOCKER_REGISTRY=registry.example.com
#   DOCKER_LOGIN_USER=...
#   DOCKER_LOGIN_PASS=...

set -euo pipefail
cd "$(dirname "$0")/.."

if [[ -f .env.deploy ]]; then
    set -a
    # shellcheck disable=SC1091
    source .env.deploy
    set +a
fi

usage() {
    # Imprime le bloc de commentaire d'en-tête (lignes 2-28).
    sed -n '2,28p' "$0" | sed 's/^# \{0,1\}//'
}

NO_DATA=0
for arg in ${1+"$@"}; do
    case "$arg" in
        --no-data) NO_DATA=1 ;;
        -h|--help) usage; exit 0 ;;
        *)
            echo "Option inconnue : $arg" >&2
            usage >&2
            exit 2
            ;;
    esac
done

: "${DOCKER_REGISTRY:?DOCKER_REGISTRY requis (variable env ou .env.deploy)}"
: "${DOCKER_LOGIN_USER:?DOCKER_LOGIN_USER requis (variable env ou .env.deploy)}"
: "${DOCKER_LOGIN_PASS:?DOCKER_LOGIN_PASS requis (variable env ou .env.deploy)}"

IMAGE_TAG="${IMAGE_TAG:-dev}"
REGISTRY_NAMESPACE="${REGISTRY_NAMESPACE:-b-laffitte-dev}"
COMPOSE_FILE="docker-compose.dev.yml"

if ! command -v docker >/dev/null 2>&1 || ! docker info >/dev/null 2>&1; then
    echo "docker introuvable ou daemon arrêté."
    exit 1
fi

echo "STOP des services existants (tag ${IMAGE_TAG})..."
if [[ "$NO_DATA" == "1" ]]; then
    echo "--no-data : suppression du volume pgdata (base repartie à vide, super admin seul)."
    docker compose -f "$COMPOSE_FILE" down -v
else
    echo "Volume pgdata conservé (données persistées)."
    docker compose -f "$COMPOSE_FILE" down
fi

echo "Cleaning des images locales (tag ${IMAGE_TAG})..."
docker compose -f "$COMPOSE_FILE" rm --force --stop --all

echo "Login au registry ${DOCKER_REGISTRY} (user: ${DOCKER_LOGIN_USER})..."
echo "$DOCKER_LOGIN_PASS" | docker login "$DOCKER_REGISTRY" -u "$DOCKER_LOGIN_USER" --password-stdin

echo "Pull des images '${REGISTRY_NAMESPACE}/palet-*:${IMAGE_TAG}'..."
docker compose -f "$COMPOSE_FILE" pull

echo "Redémarrage des services (tag ${IMAGE_TAG})..."
docker compose -f "$COMPOSE_FILE" up -d --wait

echo "Nettoyage des images non utilisées..."
docker image prune -f

echo "OK — environnement dev à jour (tag ${IMAGE_TAG}) :"
docker compose -f "$COMPOSE_FILE" ps
