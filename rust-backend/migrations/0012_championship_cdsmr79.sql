-- Intitulé du championnat des Deux-Sèvres (demande client, 16/12/2026) :
-- code CDSMR 79, nom « Championnat de Palet en Deux-Sèvres » (et non
-- « palet vendéen » dans la description).
UPDATE public.championships
SET code = 'CDSMR 79',
    name = 'Championnat de Palet en Deux-Sèvres 2026-2027',
    description = 'Championnat départemental de palet en Deux-Sèvres (79) organisé par le CDSMR 79, divisions D1 à D3. Matchs en 13 points.',
    updated_at = now()
WHERE id = 'dacf3cbf-7122-43c1-85bb-8949e71878b7';
