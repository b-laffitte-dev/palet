-- Compte super administrateur par défaut, présent dans toutes les bases
-- (migrations) et pas seulement dans le seed de dev.
-- Mot de passe : Super@Admin$000000 (hash Argon2id, params par défaut
-- de la crate argon2 : m=19456, t=2, p=1 — identique à Argon2::default()
-- utilisé par auth_service::hash_password).
-- À CHANGER dès la première mise en production réelle.
INSERT INTO public.users (
    id, email, username, password_hash, first_name, last_name,
    role, club_id, license_number, category, status, email_verified,
    last_login, created_at, updated_at
) VALUES (
    'f363e6da-b867-4d0d-9e5f-96f60b3be5b9',
    'superadmin@palet-vendeen.fr',
    NULL,
    '$argon2id$v=19$m=19456,t=2,p=1$Ym9mMTJaZlptTUo2U1krNE1HVTRWZw$ooHTidpDtWgMIZT6L7K1/BbD/S/8iwJy1qUvlWSx4Kg',
    'Super', 'Admin',
    'super_admin', NULL, 'FNSMR-000', 'senior', 'active', true,
    NULL, '2026-11-08 10:00:00+00', '2026-11-08 10:00:00+00'
)
ON CONFLICT (email) DO NOTHING;
