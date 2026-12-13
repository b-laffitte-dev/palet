-- Issue #33 (sécurité) : un `club_id` ne peut être porté que par un
-- responsable de club (role 'club'). Avant le correctif, l'inscription
-- auto-service acceptait un club_id forgé ; on purge ces valeurs.
-- (check_club_scope exige désormais role >= Club hors fédération+ pour
--  lire le détail d'un club.)
UPDATE public.users
SET club_id = NULL
WHERE club_id IS NOT NULL
  AND role <> 'club';
