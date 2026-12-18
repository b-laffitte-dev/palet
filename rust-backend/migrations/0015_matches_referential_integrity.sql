-- Intégrité référentielle des matchs et nettoyage des orphelins (issue #55).
--
-- La table `matches` n'avait aucune FK : des seeds historiques référençaient
-- des équipes/championnats inexistants (la home publique affichait des matchs
-- sans équipes). On nettoie d'abord, puis on pose les contraintes.

-- 1. Matchs dont une équipe n'existe pas (ou plus).
DELETE FROM public.matches m
WHERE NOT EXISTS (SELECT 1 FROM public.teams t WHERE t.id = m.team1_id)
   OR NOT EXISTS (SELECT 1 FROM public.teams t WHERE t.id = m.team2_id);

-- 2. Matchs dont la compétition n'existe pas (championship -> championships,
--    tournoi/coupe/amical -> competitions).
DELETE FROM public.matches m
WHERE (m.competition_type = 'championship'
        AND NOT EXISTS (SELECT 1 FROM public.championships c WHERE c.id = m.competition_id))
   OR (m.competition_type <> 'championship'
        AND NOT EXISTS (SELECT 1 FROM public.competitions c WHERE c.id = m.competition_id));

-- 3. Inscriptions d'équipes inexistantes dans un championnat.
DELETE FROM public.championship_teams ct
WHERE NOT EXISTS (SELECT 1 FROM public.teams t WHERE t.id = ct.team_id);

-- 4. Classements dont les team_id du JSON n'existent plus : on filtre le
--    tableau (les entrées avec un team_id mal formé sont écartées aussi).
UPDATE public.championship_classifications cc
SET teams = COALESCE(
    (
        SELECT jsonb_agg(elem ORDER BY (elem->>'position')::int)
        FROM jsonb_array_elements(cc.teams) AS elem
        WHERE elem->>'team_id' ~ '^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$'
          AND EXISTS (
              SELECT 1 FROM public.teams t
              WHERE t.id = (elem->>'team_id')::uuid
          )
    ),
    '[]'::jsonb
);

-- 5. Contraintes : équipes -> teams (CASCADE), championnat_teams -> teams.
ALTER TABLE public.matches
    ADD CONSTRAINT matches_team1_id_fkey FOREIGN KEY (team1_id) REFERENCES public.teams(id) ON DELETE CASCADE,
    ADD CONSTRAINT matches_team2_id_fkey FOREIGN KEY (team2_id) REFERENCES public.teams(id) ON DELETE CASCADE;

ALTER TABLE public.championship_teams
    ADD CONSTRAINT championship_teams_team_id_fkey FOREIGN KEY (team_id) REFERENCES public.teams(id) ON DELETE CASCADE;

-- 6. competition_id est polymorphique (championships OU competitions selon
--    competition_type) : pas de FK directe possible, on valide par trigger
--    (ERRCODE 23503 -> mappé 409 par le backend, comme toute violation de FK).
CREATE OR REPLACE FUNCTION public.check_match_competition_ref() RETURNS trigger AS $$
BEGIN
    IF NEW.competition_type = 'championship' THEN
        IF NOT EXISTS (SELECT 1 FROM public.championships c WHERE c.id = NEW.competition_id) THEN
            RAISE EXCEPTION 'championnat % introuvable (matches.competition_id)', NEW.competition_id
                USING ERRCODE = '23503';
        END IF;
    ELSE
        IF NOT EXISTS (SELECT 1 FROM public.competitions c WHERE c.id = NEW.competition_id) THEN
            RAISE EXCEPTION 'compétition % introuvable (matches.competition_id)', NEW.competition_id
                USING ERRCODE = '23503';
        END IF;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS matches_competition_ref_check ON public.matches;
CREATE TRIGGER matches_competition_ref_check
    BEFORE INSERT OR UPDATE ON public.matches
    FOR EACH ROW EXECUTE FUNCTION public.check_match_competition_ref();
