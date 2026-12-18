-- Unicité du code club (issue #45) : le code est un identifiant métier
-- fiable (exports, classements, recherches).
--
-- Les seeds historiques contiennent des codes en double (ex. "SAI" pour
-- trois clubs) : on renomme les doublons (suffixe = extrait de l'id, le plus
-- ancien club garde le code) AVANT de poser la contrainte, sans supprimer
-- aucune ligne (des FK entrantes players/teams n'ont pas de CASCADE).

UPDATE public.clubs c
SET code = c.code || '-' || substr(c.id::text, 1, 8)
WHERE EXISTS (
    SELECT 1 FROM public.clubs c2
    WHERE c2.code = c.code
      AND (c2.created_at < c.created_at
           OR (c2.created_at = c.created_at AND c2.id < c.id))
);

ALTER TABLE public.clubs ADD CONSTRAINT clubs_code_unique UNIQUE (code);
