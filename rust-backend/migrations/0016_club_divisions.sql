-- Évolution : un club peut être affecté à plusieurs divisions, avec une
-- équipe par division.
--
-- Avant : clubs.division (text) = une seule division, équipes non liées à une
-- division. Après : table jonction club_divisions + teams.division_id avec
-- contrainte d'unicité (club_id, division_id) = une équipe par division/club.

-- 1. Table jonction club ↔ division
CREATE TABLE public.club_divisions (
    club_id uuid NOT NULL REFERENCES public.clubs(id) ON DELETE CASCADE,
    division_id uuid NOT NULL REFERENCES public.divisions(id) ON DELETE CASCADE,
    created_at timestamp with time zone NOT NULL DEFAULT now(),
    PRIMARY KEY (club_id, division_id)
);

CREATE INDEX club_divisions_division_id_idx ON public.club_divisions (division_id);

-- 2. Lien équipe → division (une équipe par division et par club)
ALTER TABLE public.teams
    ADD COLUMN division_id uuid REFERENCES public.divisions(id) ON DELETE SET NULL;

-- Une seule équipe par (club, division) — les équipes sans division (NULL)
-- ne sont pas concernées par la contrainte.
CREATE UNIQUE INDEX teams_club_division_unique_idx
    ON public.teams (club_id, division_id)
    WHERE division_id IS NOT NULL;

CREATE INDEX teams_division_id_idx ON public.teams (division_id);

-- 3. Migration des données existantes : pour chaque club, retrouver la
-- division correspondant à son ancien champ text `division` (match sur
-- divisions.name + divisions.league = clubs.league) et l'insérer dans la
-- table jonction.
INSERT INTO public.club_divisions (club_id, division_id, created_at)
SELECT DISTINCT c.id, d.id, now()
FROM public.clubs c
JOIN public.divisions d
    ON d.name = c.division
    AND d.league = c.league
ON CONFLICT (club_id, division_id) DO NOTHING;

-- 4. Rattacher les équipes existantes à la division de leur club (une équipe
-- par club dans les données historiques : on prend la première division du
-- club).
UPDATE public.teams t
SET division_id = cd.division_id
FROM public.club_divisions cd
WHERE cd.club_id = t.club_id
  AND t.division_id IS NULL
  AND cd.division_id = (
      SELECT cd2.division_id
      FROM public.club_divisions cd2
      WHERE cd2.club_id = t.club_id
      ORDER BY cd2.created_at ASC
      LIMIT 1
  );

-- 5. L'ancien champ text clubs.division devient nullable (déprécié, remplacé
-- par la table jonction). On le conserve pour ne pas casser les seeds
-- historiques, mais le code ne l'utilise plus.
ALTER TABLE public.clubs ALTER COLUMN division DROP NOT NULL;
