-- Règle métier : un match est lié à EXACTEMENT UN parent — soit un
-- championnat (table `championships`), soit un tournoi (table `competitions`).
--
-- Avant : association polymorphe `competition_id` + `competition_type`
-- validée par trigger (pas de FK réelle, types Cup/Friendly ambigus).
-- Après : deux colonnes FK explicites `championship_id` / `tournament_id`
-- avec une contrainte CHECK garantissant l'exclusivité (arc exclusif).

-- 1. Nouvelles colonnes nullable avec vraies FK.
ALTER TABLE public.matches
    ADD COLUMN championship_id uuid REFERENCES public.championships(id) ON DELETE CASCADE,
    ADD COLUMN tournament_id uuid REFERENCES public.competitions(id) ON DELETE CASCADE;

-- 2. Migration des données existantes :
--    competition_type = 'championship' -> championship_id
--    sinon (tournament/cup/friendly)   -> tournament_id
UPDATE public.matches SET championship_id = competition_id WHERE competition_type = 'championship';
UPDATE public.matches SET tournament_id = competition_id WHERE competition_type <> 'championship';

-- 3. Contrainte d'exclusivité : exactement un parent doit être renseigné.
ALTER TABLE public.matches
    ADD CONSTRAINT matches_parent_exclusive_check CHECK (
        (championship_id IS NOT NULL AND tournament_id IS NULL)
        OR (championship_id IS NULL AND tournament_id IS NOT NULL)
    );

-- 4. Les colonnes sont désormais NOT NULL côté applicatif via la CHECK :
--    on ne peut pas mettre de NOT NULL simple car chaque ligne n'a qu'un
--    des deux parents. La CHECK garantit qu'au moins un est présent.

-- 5. Index sur les nouvelles FK pour les jointures et recherches.
CREATE INDEX matches_championship_id_idx ON public.matches (championship_id) WHERE championship_id IS NOT NULL;
CREATE INDEX matches_tournament_id_idx ON public.matches (tournament_id) WHERE tournament_id IS NOT NULL;

-- 6. Suppression de l'ancien mécanisme polymorphe.
DROP TRIGGER IF EXISTS matches_competition_ref_check ON public.matches;
DROP FUNCTION IF EXISTS public.check_match_competition_ref();

ALTER TABLE public.matches
    DROP COLUMN competition_id,
    DROP COLUMN competition_type;
