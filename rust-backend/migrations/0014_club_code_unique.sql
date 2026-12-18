-- Unicité du code club (issue #45) : le code est un identifiant métier
-- fiable (exports, classements, recherches). Aucun DELETE ici : des FK
-- entrantes (players.club_id, teams.club_id) n'ont pas de CASCADE.
ALTER TABLE public.clubs ADD CONSTRAINT clubs_code_unique UNIQUE (code);
