-- Évolution : hiérarchie Fédération → Ligue → Division.
--
-- Avant : `league` était un texte libre sur divisions, clubs et championnats,
-- sans table de référence. Après : table `leagues` rattachée à une fédération
-- (`federation_id`, NULL possible comme `clubs.federation_id`), et `league_id`
-- sur divisions/clubs/championnats (NOT NULL ; la suppression d'une ligue
-- référencée est bloquée par la FK -> 409 via 23503, issue #51).
--
-- Les données existantes sont migrées par match sur le nom : une ligue est
-- créée par nom distinct trouvé dans les trois tables, puis chaque ligne est
-- rattachée à la ligue de même nom.

-- 1. Table de référence des ligues
CREATE TABLE public.leagues (
    id uuid PRIMARY KEY,
    name text NOT NULL,
    federation_id uuid REFERENCES public.federations(id) ON DELETE SET NULL,
    created_at timestamp with time zone NOT NULL DEFAULT now(),
    updated_at timestamp with time zone NOT NULL DEFAULT now()
);

-- Unicité du nom par fédération (NULLS NOT DISTINCT : deux ligues sans
-- fédération ne peuvent pas porter le même nom).
CREATE UNIQUE INDEX leagues_federation_name_unique_idx
    ON public.leagues (federation_id, name) NULLS NOT DISTINCT;

-- 2. Backfill : une ligue par nom distinct présent dans les données
INSERT INTO public.leagues (id, name)
SELECT gen_random_uuid(), v.league
FROM (
    SELECT league FROM public.divisions
    UNION
    SELECT league FROM public.clubs
    UNION
    SELECT league FROM public.championships
) v
ON CONFLICT DO NOTHING;

-- 3. divisions : league texte -> league_id
ALTER TABLE public.divisions
    ADD COLUMN league_id uuid REFERENCES public.leagues(id);

UPDATE public.divisions d
SET league_id = l.id
FROM public.leagues l
WHERE l.name = d.league;

ALTER TABLE public.divisions
    DROP CONSTRAINT IF EXISTS divisions_league_season_name_key,
    ALTER COLUMN league_id SET NOT NULL,
    DROP COLUMN league;

CREATE UNIQUE INDEX divisions_league_season_name_unique_idx
    ON public.divisions (league_id, season, name);

CREATE INDEX divisions_league_id_idx ON public.divisions (league_id);

-- 4. clubs : league texte -> league_id
ALTER TABLE public.clubs
    ADD COLUMN league_id uuid REFERENCES public.leagues(id);

UPDATE public.clubs c
SET league_id = l.id
FROM public.leagues l
WHERE l.name = c.league;

ALTER TABLE public.clubs
    ALTER COLUMN league_id SET NOT NULL,
    DROP COLUMN league;

CREATE INDEX clubs_league_id_idx ON public.clubs (league_id);

-- 5. championnats : league texte -> league_id
ALTER TABLE public.championships
    ADD COLUMN league_id uuid REFERENCES public.leagues(id);

UPDATE public.championships ch
SET league_id = l.id
FROM public.leagues l
WHERE l.name = ch.league;

ALTER TABLE public.championships
    ALTER COLUMN league_id SET NOT NULL,
    DROP COLUMN league;

CREATE INDEX championships_league_id_idx ON public.championships (league_id);
