-- Vague RBAC : hiérarchie totale Fan < Joueur < Club < Federation < SuperAdmin
-- (palet_shared::UserRole, serde snake_case). L'inscription crée un compte
-- 'fan' par défaut ; l'ancien rôle 'arbitre' est fondu dans 'federation'
-- (l'arbitrage est une capacité du rôle fédération).

ALTER TABLE public.users DROP CONSTRAINT users_role_check;

UPDATE public.users SET role = 'joueur' WHERE role = 'player';
UPDATE public.users SET role = 'club' WHERE role = 'club_admin';
UPDATE public.users SET role = 'federation' WHERE role IN ('commission_admin', 'arbitre');

ALTER TABLE public.users
    ADD CONSTRAINT users_role_check
    CHECK (role IN ('fan', 'joueur', 'club', 'federation', 'super_admin'));

ALTER TABLE public.users ALTER COLUMN role SET DEFAULT 'fan';
