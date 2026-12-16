-- Suppression des données Vendée (85) — décision du 16/12/2026 : le site est
-- dédié aux Deux-Sèvres (79), on ne garde que la notion de jeu de palet.
-- La table matches n'a pas de FK sur competition_id/teams : on supprime
-- explicitement les matchs concernés avant clubs/équipes/joueurs.

-- Matchs du championnat de Vendée ou d'équipes de clubs vendéens.
DELETE FROM public.matches
WHERE competition_id = '0ce2a49c-23de-4fb0-8438-4580f7259e14'
   OR team1_id IN (SELECT t.id FROM public.teams t JOIN public.clubs c ON c.id = t.club_id WHERE c.league = 'Vendée')
   OR team2_id IN (SELECT t.id FROM public.teams t JOIN public.clubs c ON c.id = t.club_id WHERE c.league = 'Vendée');

-- Comptes rattachés à un club vendéen -> rattachés au club de Niort (79).
UPDATE public.users
SET club_id = '38c14d11-aa95-4f48-aff9-c2a2422669e1'
WHERE club_id IN (SELECT id FROM public.clubs WHERE league = 'Vendée');

-- Équipes, joueurs et effectifs des clubs vendéens.
DELETE FROM public.team_players
WHERE team_id IN (SELECT id FROM public.teams WHERE club_id IN (SELECT id FROM public.clubs WHERE league = 'Vendée'));
DELETE FROM public.teams WHERE club_id IN (SELECT id FROM public.clubs WHERE league = 'Vendée');
DELETE FROM public.players WHERE club_id IN (SELECT id FROM public.clubs WHERE league = 'Vendée');

-- Clubs puis championnat de Vendée (cascade sur championship_teams et
-- championship_classifications).
DELETE FROM public.clubs WHERE league = 'Vendée';
DELETE FROM public.championships WHERE league = 'Vendée';
