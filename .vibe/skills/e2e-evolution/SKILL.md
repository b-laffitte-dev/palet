---
name: e2e-evolution
description: >-
  Garder la suite E2E Playwright (e2e/) à jour de chaque évolution du projet :
  nouvelle route ou page, nouveau rôle / matrice RBAC, nouvel endpoint API,
  changement de schéma DB ou de seed. À charger dès qu'une demande fait évoluer
  l'application et que les tests E2E risquent de devenir KO.
triggers:
  - e2e, playwright, "tests e2e", "tests E2E KO", "mettre à jour les tests e2e"
  - évolution, évolution de l'app, nouvelle fonctionnalité
  - nouvelle route, nouvelle page, nouveau rôle, RBAC, droits d'accès, garde de route
  - nouvel endpoint API, changement d'API, migration SQL, seed
---

# E2E — faire évoluer les tests à chaque évolution de l'app

Règle d'or : **toute évolution de l'application qui touche une route, un rôle,
un endpoint, un schéma DB ou le seed doit s'accompagner de la mise à jour des
tests E2E dans le même changement.** Une suite E2E en retard = KO en CI.

## 1. Prérequis pour exécuter la suite

Deux serveurs doivent tourner (hors Playwright) :

- API Actix sur `http://localhost:3000` (docker compose ou `cargo run -p palet-backend`)
- Frontend Dioxus via `dx serve --port 8081` (voir `scripts/dev.sh`)

Commandes (depuis `e2e/`) :

```bash
cd e2e && npx playwright test                 # toute la suite
cd e2e && npx playwright test tests/rbac.spec.ts   # un seul spec
E2E_BASE_URL=http://localhost:8080 E2E_API_URL=http://localhost:3000 npx playwright test  # surcharge
```

## 2. Structure des specs (e2e/tests/)

| Fichier | Rôle |
|---|---|
| `session.ts` | Helpers de session par rôle (PAS un spec) : `ACCOUNTS`, `ensureSession`, `promote`, `sessionFor`, `seedSession` |
| `api-smoke.spec.ts` | Fumée API : chaque endpoint public -> 200, endpoints protégés -> 401 sans session |
| `auth-flow.spec.ts` | Flux UI connexion/inscription, rôle par défaut à l'inscription |
| `pages.spec.ts` | Rendu sans erreur des routes accessibles à tout compte connecté (fan+) + détails + 404 + redirections anonymes |
| `rbac.spec.ts` | Matrice d'accès par rôle (garde de route UI) + endpoints `/admin/*` (401/403/200, anti-verrouillage) |
| `inspect.spec.ts` | Dump non bloquant du texte de chaque route (session super admin) |

## 3. Check-list à chaque évolution

1. **Nouvelle route/page publique ou connectée** -> l'ajouter à `staticRoutes`
   dans `pages.spec.ts` (ou `inspect.spec.ts`).
2. **Nouvelle route à accès restreint par rôle** (garde de route,
   `required_role` dans `rust-frontend/src/utils/nav.rs`) ->
   - l'enlever des routes génériques de `pages.spec.ts` ;
   - ajouter un test dans `rbac.spec.ts` : accès avec une session du bon rôle
     (`sessionFor(request, '<role>')`), redirection `/` avec un rôle
     insuffisant, redirection `/federation` en anonyme.
3. **Nouveau rôle ou changement de hiérarchie** -> mettre à jour `ACCOUNTS`
   dans `session.ts`, la matrice dans `rbac.spec.ts`, et la migration SQL
   (`rust-backend/migrations/`) + le seed (`dev-data/users_seed.sql`).
4. **Nouvel endpoint API** -> test de fumée dans `api-smoke.spec.ts`
   (200 + `ApiResponse.success`, ou 401/403 si protégé).
5. **Nouvel endpoint admin (RBAC)** -> tests dans `rbac.spec.ts` :
   401 sans token, 403 avec un rôle insuffisant, 200 avec super admin,
   cas métier (ex. 403 sur son propre compte).
6. **Changement de comportement UI** (redirection après login, libellés,
   formulaires) -> mettre à jour `auth-flow.spec.ts` / `pages.spec.ts`.
7. **Changement de schéma DB** -> migration dans
   `rust-backend/migrations/`, seed à jour, et rejouer la migration sur la
   base dev si besoin.

## 4. Conventions

- Sessions par rôle via `sessionFor(request, role)` : le compte est créé via
  `POST /auth/register` (rôle `fan` par défaut) puis promu via
  `PATCH /admin/users/{id}/role` avec la session super admin — dogfooding du
  RBAC, pas de SQL direct.
- Ne jamais injecter de rôle à la main dans le localStorage : passer par
  `login` pour avoir un vrai JWT avec le bon rôle dans les claims.
- `inspect.spec.ts` tourne avec une session **super admin** pour que toutes
  les routes restreintes rendent leur vraie page.
- Toujours vérifier `npx playwright test` en entier avant de livrer
  l'évolution ; investiguer toute régression avant de merger.
