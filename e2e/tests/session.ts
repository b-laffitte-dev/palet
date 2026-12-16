import { APIRequestContext, Page } from '@playwright/test';

// Helpers de session E2E : comptes par rôle, créés via l'API puis promus via
// l'endpoint admin (dogfooding du RBAC). Mot de passe commun : Password123!.

export const API = process.env.E2E_API_URL ?? 'http://localhost:3000';

export const ACCOUNTS = {
  joueur: { email: 'test.e2e@example.com', password: 'Password123!' },
  club: { email: 'e2e.club@example.com', password: 'Password123!' },
  federation: { email: 'e2e.federation@example.com', password: 'Password123!' },
  superAdmin: { email: 'superadmin@palet-vendeen.fr', password: 'Super@Admin$000000' },
} as const;

export type RoleKey = keyof typeof ACCOUNTS;

/// Valeur du rôle côté API (serde snake_case de palet_shared::UserRole).
const API_ROLES: Record<RoleKey, string> = {
  joueur: 'joueur',
  club: 'club',
  federation: 'federation',
  superAdmin: 'super_admin',
};

export interface Session {
  access: string;
  refresh: string;
  user: string;
  role: string;
}

/// Crée le compte s'il n'existe pas (idempotent) puis retourne une session.
export async function ensureSession(
  request: APIRequestContext,
  account: { email: string; password: string },
): Promise<Session> {
  await request.post(`${API}/auth/register`, {
    data: {
      email: account.email,
      password: account.password,
      first_name: 'Test',
      last_name: 'E2E',
    },
  });
  const res = await request.post(`${API}/auth/login`, {
    data: { email: account.email, password: account.password },
  });
  if (!res.ok()) {
    throw new Error(`login API ${account.email}: ${res.status()} ${await res.text()}`);
  }
  const json: any = await res.json();
  return {
    access: json.data.token.access_token,
    refresh: json.data.token.refresh_token,
    user: JSON.stringify(json.data.user),
    role: json.data.user.role,
  };
}

/// Promeut un compte au rôle donné via l'API admin (super admin requis).
/// `clubId` optionnel : rattache le compte à ce club (réservé au rôle club).
export async function promote(
  request: APIRequestContext,
  superAdmin: Session,
  email: string,
  role: string,
  clubId?: string,
): Promise<void> {
  const list = await request.get(`${API}/admin/users`, {
    headers: { Authorization: `Bearer ${superAdmin.access}` },
  });
  const users: any[] = (await list.json()).data;
  const target = users.find((u) => u.email === email);
  if (!target) throw new Error(`compte ${email} introuvable dans /admin/users`);
  const res = await request.patch(`${API}/admin/users/${target.id}/role`, {
    headers: { Authorization: `Bearer ${superAdmin.access}` },
    data: { role, ...(clubId ? { club_id: clubId } : {}) },
  });
  if (!res.ok()) {
    throw new Error(`promotion ${email} -> ${role}: ${res.status()} ${await res.text()}`);
  }
}

/// Injecte la session dans le localStorage du navigateur (clés palet.*).
export function seedSession(page: Page, session: Session): void {
  page.addInitScript(
    ([access, refresh, user]) => {
      localStorage.setItem('palet.access_token', access);
      localStorage.setItem('palet.refresh_token', refresh);
      localStorage.setItem('palet.user', user);
    },
    [session.access, session.refresh, session.user],
  );
}

/// Session d'un compte de rôle donné, promue si nécessaire (idempotent).
export async function sessionFor(request: APIRequestContext, role: RoleKey): Promise<Session> {
  const apiRole = API_ROLES[role];
  const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
  const account = ACCOUNTS[role];
  let session = await ensureSession(request, account);
  if (session.role !== apiRole) {
    await promote(request, superAdmin, account.email, apiRole);
    session = await ensureSession(request, account);
  }
  if (session.role !== apiRole) {
    throw new Error(`compte ${account.email} a le rôle ${session.role}, attendu ${apiRole}`);
  }
  return session;
}

/// Session du compte `club` rattaché au club `clubId` (promu via l'admin RBAC,
/// re-login pour avoir les nouveaux claims dans le JWT).
export async function sessionForClub(
  request: APIRequestContext,
  clubId: string,
): Promise<Session> {
  const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
  const account = ACCOUNTS.club;
  let session = await ensureSession(request, account);
  const user = JSON.parse(session.user);
  if (session.role !== API_ROLES.club || user.club_id !== clubId) {
    await promote(request, superAdmin, account.email, API_ROLES.club, clubId);
    session = await ensureSession(request, account);
  }
  return session;
}
