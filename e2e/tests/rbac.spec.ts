import { test, expect } from '@playwright/test';
import { API, ACCOUNTS, ensureSession, seedSession, sessionFor } from './session';

// ---------------------------------------------------------------------------
// RBAC : matrice d'accès des routes (garde de route) et endpoints /admin.
// Hiérarchie des rôles : fan < joueur < club < federation < super_admin.
// Comptes : voir tests/session.ts (promus via l'API admin, mot de passe commun).
// ---------------------------------------------------------------------------

test.describe('API /admin (super admin uniquement)', () => {
  test('GET /admin/users sans token -> 401', async ({ request }) => {
    const res = await request.get(`${API}/admin/users`);
    expect(res.status()).toBe(401);
  });

  test('GET /admin/users avec un compte joueur -> 403', async ({ request }) => {
    const session = await ensureSession(request, ACCOUNTS.joueur);
    const res = await request.get(`${API}/admin/users`, {
      headers: { Authorization: `Bearer ${session.access}` },
    });
    expect(res.status()).toBe(403);
  });

  test('GET /admin/users en super admin -> 200 + liste de profils', async ({ request }) => {
    const session = await ensureSession(request, ACCOUNTS.superAdmin);
    const res = await request.get(`${API}/admin/users`, {
      headers: { Authorization: `Bearer ${session.access}` },
    });
    expect(res.status()).toBe(200);
    const json: any = await res.json();
    expect(json.success).toBe(true);
    expect(Array.isArray(json.data)).toBe(true);
    expect(json.data.length).toBeGreaterThan(0);
    expect(json.data[0].role).toBeDefined();
    // jamais de hash de mot de passe exposé
    expect(JSON.stringify(json.data)).not.toContain('password_hash');
  });

  test('PATCH /admin/users/{id}/role en super admin -> 200, rôle changé', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const joueur = await ensureSession(request, ACCOUNTS.joueur);
    const targetId = JSON.parse(joueur.user).id;
    const res = await request.patch(`${API}/admin/users/${targetId}/role`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
      data: { role: 'joueur' },
    });
    expect(res.status()).toBe(200);
    const json: any = await res.json();
    expect(json.data.role).toBe('joueur');
  });

  test('PATCH son propre rôle -> 403 (anti-verrouillage)', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const selfId = JSON.parse(superAdmin.user).id;
    const res = await request.patch(`${API}/admin/users/${selfId}/role`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
      data: { role: 'fan' },
    });
    expect(res.status()).toBe(403);
  });

  test('PATCH /admin/users/{id}/status sans token -> 401', async ({ request }) => {
    const res = await request.patch(`${API}/admin/users/00000000-0000-0000-0000-000000000000/status`, {
      data: { status: 'active' },
    });
    expect(res.status()).toBe(401);
  });

  test('PATCH /admin/users/{id}/status avec un compte joueur -> 403', async ({ request }) => {
    const session = await ensureSession(request, ACCOUNTS.joueur);
    const res = await request.patch(`${API}/admin/users/00000000-0000-0000-0000-000000000000/status`, {
      headers: { Authorization: `Bearer ${session.access}` },
      data: { status: 'active' },
    });
    expect(res.status()).toBe(403);
  });

  test('PATCH /admin/users/{id}/status en super admin -> 200, statut changé puis restauré', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const joueur = await ensureSession(request, ACCOUNTS.joueur);
    const targetId = JSON.parse(joueur.user).id;
    const headers = { Authorization: `Bearer ${superAdmin.access}` };
    const res = await request.patch(`${API}/admin/users/${targetId}/status`, {
      headers,
      data: { status: 'suspended' },
    });
    expect(res.status(), await res.text()).toBe(200);
    expect((await res.json()).data.status).toBe('suspended');
    const restore = await request.patch(`${API}/admin/users/${targetId}/status`, {
      headers,
      data: { status: 'active' },
    });
    expect(restore.status()).toBe(200);
  });
});

test.describe('garde de route par rôle (UI)', () => {
  test('anonyme sur /admin -> redirection /federation', async ({ page }) => {
    await page.goto('/admin', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });
  });

  test('joueur sur /admin -> redirection / (rôle insuffisant)', async ({ page, request }) => {
    const session = await sessionFor(request, 'joueur');
    seedSession(page, session);
    await page.goto('/admin', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/$/, { timeout: 20_000 });
  });

  test('compte club sur /mon-club -> page accessible (pas de redirection)', async ({ page, request }) => {
    const session = await sessionFor(request, 'club');
    seedSession(page, session);
    await page.goto('/mon-club', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(page.url()).toContain('/mon-club');
    const text = await page.locator('#main').innerText();
    expect(text.toLowerCase()).toContain('mon club');
  });

  test('joueur sur /mon-club -> redirection /', async ({ page, request }) => {
    const session = await sessionFor(request, 'joueur');
    seedSession(page, session);
    await page.goto('/mon-club', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/$/, { timeout: 20_000 });
  });

  test('compte fédération sur /arbitrage -> page accessible', async ({ page, request }) => {
    const session = await sessionFor(request, 'federation');
    seedSession(page, session);
    await page.goto('/arbitrage', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(page.url()).toContain('/arbitrage');
  });

  test('super admin sur /admin -> page administration avec la table des utilisateurs', async ({ page, request }) => {
    const session = await sessionFor(request, 'superAdmin');
    seedSession(page, session);
    await page.goto('/admin', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(page.url()).toContain('/admin');
    const text = await page.locator('#main').innerText();
    expect(text.toLowerCase()).toContain('administration');
    expect(text).toContain(ACCOUNTS.superAdmin.email);
    // lien Administration présent dans la navigation
    await expect(page.locator('header a[href="/admin"]').first()).toHaveCount(1);
  });

  test('joueur : pas de lien Administration dans le header', async ({ page, request }) => {
    const session = await sessionFor(request, 'joueur');
    seedSession(page, session);
    await page.goto('/', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    await expect(page.locator('header a', { hasText: 'Administration' })).toHaveCount(0);
  });
});

// ---------------------------------------------------------------------------
// Matrice de garde complète : chaque route protégée (required_role dans
// rust-frontend/src/utils/nav.rs) est testée avec les 3 cas quand ils ont un
// sens : anonyme -> /federation, rôle insuffisant -> /, bon rôle -> accès.
// ---------------------------------------------------------------------------

test.describe('matrice garde de route (toutes les routes protégées)', () => {
  let detailIds: Record<string, string> = {};

  test.beforeAll(async ({ request }) => {
    const first = async (p: string): Promise<string> => {
      const r = await request.get(`${API}${p}`);
      if (!r.ok()) return '';
      const j: any = await r.json();
      const arr = j?.data?.data ?? j?.data ?? [];
      return Array.isArray(arr) && arr.length > 0 ? arr[0].id : '';
    };
    detailIds = {
      championnat: await first('/championnats'),
      competition: await first('/competitions'),
      club: await first('/clubs'),
      joueur: await first('/joueurs'),
      match: await first('/matchs'),
    };
  });

  // Routes de détail fan+ : l'id du seed n'est connu qu'au runtime.
  const detailTemplates: Array<[string, keyof typeof detailIds]> = [
    ['/championnats/', 'championnat'],
    ['/tournois/', 'competition'],
    ['/clubs/', 'club'],
    ['/joueurs/', 'joueur'],
  ];

  for (const [prefix, key] of detailTemplates) {
    test(`garde ${prefix}{id} : anonyme -> /federation, connecté (fan+) -> accès`, async ({ page, request }) => {
      const id = detailIds[key];
      if (!id) return;
      const route = `${prefix}${id}`;
      await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.waitForURL(/\/federation$/, { timeout: 20_000 });
      const session = await sessionFor(request, 'joueur');
      seedSession(page, session);
      await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.waitForSelector('#main *', { timeout: 20_000 });
      expect(new URL(page.url()).pathname, `${route} : pas de redirection attendue`).toBe(route);
    });
  }

  // Routes fan de base ; les routes de détail (id du seed, résolu en
  // beforeAll) sont ajoutées ensuite.
  const fanRoutes = [
    '/',
    '/championnats',
    '/tournois',
    '/clubs',
    '/joueurs',
    '/mon-compte',
    '/notifications',
    '/recherche/palet',
  ];

  for (const route of fanRoutes) {
    test(`garde ${route} : anonyme -> /federation, connecté (fan+) -> accès`, async ({ page, request }) => {
      // cas anonyme : redirection vers /federation
      await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.waitForURL(/\/federation$/, { timeout: 20_000 });
      // cas bon rôle : un compte joueur (>= fan) accède à la page
      const session = await sessionFor(request, 'joueur');
      seedSession(page, session);
      await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.waitForSelector('#main *', { timeout: 20_000 });
      const path = new URL(route, 'http://x').pathname;
      expect(new URL(page.url()).pathname, `${route} : pas de redirection attendue`).toBe(path);
    });
  }

  test('garde /mon-club : anonyme -> /federation', async ({ page }) => {
    await page.goto('/mon-club', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });
  });

  test('garde /arbitrage : anonyme -> /federation, fan -> /, fédération -> accès', async ({ page, request }) => {
    await page.goto('/arbitrage', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });

    const fan = await sessionFor(request, 'joueur');
    seedSession(page, fan);
    await page.goto('/arbitrage', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/$/, { timeout: 20_000 });

    const federation = await sessionFor(request, 'federation');
    seedSession(page, federation);
    await page.goto('/arbitrage', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(new URL(page.url()).pathname).toBe('/arbitrage');
  });

  test('garde /arbitrage/{id} : anonyme -> /federation, fan -> /, fédération -> accès', async ({ page, request }) => {
    const id = detailIds.match || '00000000-0000-0000-0000-000000000000';
    const route = `/arbitrage/${id}`;

    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });

    const fan = await sessionFor(request, 'joueur');
    seedSession(page, fan);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/$/, { timeout: 20_000 });

    const federation = await sessionFor(request, 'federation');
    seedSession(page, federation);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(new URL(page.url()).pathname).toBe(route);
  });

  test('garde /admin : anonyme -> /federation (le cas fan -> / et super admin -> accès sont déjà couverts ci-dessus)', async ({ page }) => {
    await page.goto('/admin', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });
  });
});
