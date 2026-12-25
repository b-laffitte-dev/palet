-- Feuille de match officielle (Commission Deux-Sévrienne du Palet).
--
-- Reprend le formulaire papier « Feuille de Match 2026-2027 » : en-tête
-- (championnat, division, date, journée, horaires), composition des équipes
-- (P-1 à P-6 par club), scores, signatures des responsables et remarques.
--
-- Une feuille est rattachée à un match (matches.id) et référence les deux
-- équipes engagées. Comme matches.team1_id/team2_id (migration 0015), les
-- colonnes club_a_id/club_b_id référencent teams(id) : le handler garantit
-- qu'elles valent team1_id ou team2_id du match. En Vague 1 (une équipe par
-- club, id = club_id) cet identifiant est aussi celui du club.
-- Les joueurs sont stockés en JSONB dans la feuille pour préserver la saisie
-- libre (nom/prénom, licence) même hors effectif.

CREATE TABLE public.match_sheets (
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    match_id uuid NOT NULL,

    -- En-tête
    championnat text,
    division text,
    date timestamp with time zone NOT NULL,
    journee integer,
    heure_debut text,
    heure_fin text,
    temps_match text,
    lieu text,

    -- Équipes engagées (références vers teams.id, comme matches.team1_id)
    club_a_id uuid NOT NULL,
    club_b_id uuid NOT NULL,
    nom_responsable_a text,
    nom_responsable_b text,

    -- Composition (tableaux JSONB de MatchSheetPlayer, P-1 à P-6)
    joueurs_a jsonb NOT NULL DEFAULT '[]'::jsonb,
    joueurs_b jsonb NOT NULL DEFAULT '[]'::jsonb,

    -- Scores
    score_a integer,
    score_b integer,
    plaque text,
    exempts_a integer,
    exempts_b integer,

    -- Pied de feuille
    remarques text,
    signature_a text,
    signature_b text,

    -- Timestamps
    created_at timestamp with time zone NOT NULL DEFAULT now(),
    updated_at timestamp with time zone NOT NULL DEFAULT now(),

    CONSTRAINT match_sheets_pkey PRIMARY KEY (id),
    CONSTRAINT match_sheets_match_id_fkey FOREIGN KEY (match_id)
        REFERENCES public.matches(id) ON DELETE CASCADE,
    CONSTRAINT match_sheets_club_a_id_fkey FOREIGN KEY (club_a_id)
        REFERENCES public.teams(id) ON DELETE CASCADE,
    CONSTRAINT match_sheets_club_b_id_fkey FOREIGN KEY (club_b_id)
        REFERENCES public.teams(id) ON DELETE CASCADE,
    CONSTRAINT match_sheets_match_id_unique UNIQUE (match_id)
);

CREATE INDEX match_sheets_match_id_idx ON public.match_sheets(match_id);
CREATE INDEX match_sheets_club_a_id_idx ON public.match_sheets(club_a_id);
CREATE INDEX match_sheets_club_b_id_idx ON public.match_sheets(club_b_id);
