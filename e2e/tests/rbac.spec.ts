import { test, expect, APIRequestContext } from '@playwright/test';
import { API, ACCOUNTS, ensureSession, promote, seedSession, sessionFor, sessionForClub, type Session } from './session';

// ---------------------------------------------------------------------------
// RBAC : matrice d'accès des routes (garde de route) et endpoints /admin.
// Hiérarchie des rôles : fan < joueur < club < federation < super_admin.
// Comptes : voir tests/session.ts (promus via l'API admin, mot de passe commun).
// ---------------------------------------------------------------------------

/// Migration 0018 (Fédération → Ligue → Division) : les créations de club,
/// division et championnat exigent un `league_id` existant. Résout la première
/// ligue existante, ou en crée une (avec sa fédération) à la volée.
async function ensureLeagueId(
  request: APIRequestContext,
  h: Record<string, string>,
): Promise<string> {
  const jsonHeaders = { ...h, 'Content-Type': 'application/json' };
  const list = await request.get(`${API}/admin/leagues`, { headers: h });
  const leagues = (await list.json())?.data ?? [];
  if (Array.isArray(leagues) && leagues.length > 0) return leagues[0].id;
  const fedsRes = await request.get(`${API}/admin/federations`, { headers: h });
  const feds = (await fedsRes.json())?.data ?? [];
  let fedId = Array.isArray(feds) && feds.length > 0 ? feds[0].id : null;
  if (!fedId) {
    const res = await request.post(`${API}/admin/federations`, {
      headers: jsonHeaders,
      data: { name: `E2E Féd Ligue ${Date.now()}` },
    });
    fedId = (await res.json()).data.id;
  }
  const res = await request.post(`${API}/admin/leagues`, {
    headers: jsonHeaders,
    data: { name: `E2E Ligue ${Date.now()}`, federation_id: fedId },
  });
  return (await res.json()).data.id;
}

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

  test('PUT /admin/users/{id} : club_id forcé à NULL si le rôle effectif n’est pas club (pas de 400)', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const list = await request.get(`${API}/clubs`, { headers: h });
    const clubId = (await list.json()).data.data[0].id;

    // Compte club rattaché au club.
    const email = `e2e-put-club-${Date.now()}@example.com`;
    const create = await request.post(`${API}/admin/users`, {
      headers: h,
      data: { email, password: 'Password123!', first_name: 'P', last_name: 'U', role: 'club', club_id: clubId },
    });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const createJson: any = await create.json();
    const id = createJson.data.id;
    expect(createJson.data.club_id).toBe(clubId);

    // Rétrogradé en fan en envoyant quand même un club_id -> 200, club_id effacé.
    const upd = await request.put(`${API}/admin/users/${id}`, {
      headers: h,
      data: { role: 'fan', club_id: clubId },
    });
    expect(upd.status(), await upd.text()).toBe(200);
    const updJson: any = await upd.json();
    expect(updJson.data.role).toBe('fan');
    expect(updJson.data.club_id).toBeNull();

    // Remettre club + club, puis changer le rôle sans toucher à club_id -> effacé aussi.
    const up2 = await request.put(`${API}/admin/users/${id}`, { headers: h, data: { role: 'club', club_id: clubId } });
    expect((await up2.json()).data.club_id).toBe(clubId);
    const up3 = await request.put(`${API}/admin/users/${id}`, { headers: h, data: { role: 'joueur' } });
    expect(up3.status(), await up3.text()).toBe(200);
    expect((await up3.json()).data.club_id).toBeNull();

    await request.delete(`${API}/admin/users/${id}`, { headers: h });
  });
});

// ---------------------------------------------------------------------------
// Espace super admin CRUD : chaque liste /admin/* répond 401 sans token,
// 403 avec un rôle insuffisant, 200 en super admin ; cas métier
// (anti-verrouillage, 404, 409) sur /admin/users.
// ---------------------------------------------------------------------------

test.describe('API /admin CRUD (super admin uniquement)', () => {
  const adminLists = [
    '/admin/users',
    '/admin/clubs',
    '/admin/federations',
    '/admin/leagues',
    '/admin/divisions',
    '/admin/joueurs',
    '/admin/equipes',
    '/admin/competitions',
    '/admin/championnats',
    '/admin/matchs',
    '/admin/actualites',
  ];

  for (const ep of adminLists) {
    test(`GET ${ep} : 401 sans token, 403 joueur, 200 super admin`, async ({ request }) => {
      const anon = await request.get(`${API}${ep}`);
      expect(anon.status()).toBe(401);

      const joueur = await ensureSession(request, ACCOUNTS.joueur);
      const ko = await request.get(`${API}${ep}`, {
        headers: { Authorization: `Bearer ${joueur.access}` },
      });
      expect(ko.status()).toBe(403);

      const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
      const ok = await request.get(`${API}${ep}`, {
        headers: { Authorization: `Bearer ${superAdmin.access}` },
      });
      const body = await ok.text();
      expect(ok.status(), `GET ${ep} -> ${ok.status()} ${body.slice(0, 200)}`).toBe(200);
      expect(JSON.parse(body).success).toBe(true);
    });
  }

  test('DELETE /admin/users/{self} -> 403 (anti-verrouillage)', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const selfId = JSON.parse(superAdmin.user).id;
    const res = await request.delete(`${API}/admin/users/${selfId}`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
    });
    expect(res.status(), await res.text()).toBe(403);
  });

  test('PUT /admin/users/{self} avec changement de rôle -> 403 (anti-verrouillage)', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const selfId = JSON.parse(superAdmin.user).id;
    const res = await request.put(`${API}/admin/users/${selfId}`, {
      headers: { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' },
      data: { role: 'fan' },
    });
    expect(res.status(), await res.text()).toBe(403);
  });

  test('GET /admin/users/{uuid-inconnu} en super admin -> 404 JSON', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const res = await request.get(`${API}/admin/users/00000000-0000-0000-0000-000000000000`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
    });
    expect(res.status()).toBe(404);
    const json: any = await res.json();
    expect(json.success).toBe(false);
  });

  test('POST /admin/users avec un email déjà pris -> 409', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const res = await request.post(`${API}/admin/users`, {
      headers: { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' },
      data: {
        email: ACCOUNTS.superAdmin.email,
        password: 'Password123!',
        first_name: 'Doublon',
        last_name: 'E2E',
        role: 'fan',
      },
    });
    expect(res.status(), await res.text()).toBe(409);
    const json: any = await res.json();
    expect(json.success).toBe(false);
  });

  test('POST /admin/users avec un email invalide -> 400', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const res = await request.post(`${API}/admin/users`, {
      headers: { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' },
      data: {
        email: 'pas-un-email',
        password: 'Password123!',
        first_name: 'Bad',
        last_name: 'Email',
        role: 'fan',
      },
    });
    expect(res.status(), await res.text()).toBe(400);
  });

  test('POST /admin/federations en super admin -> 201 avec slug dérivé du nom', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const name = `E2E Féd RBAC ${Date.now()}`;
    const res = await request.post(`${API}/admin/federations`, {
      headers: { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' },
      data: { name },
    });
    expect(res.status(), await res.text()).toBe(201);
    const fed: any = (await res.json()).data;
    expect(fed.slug).toBeTruthy();
    // cleanup
    await request.delete(`${API}/admin/federations/${fed.id}`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
    });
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
    // attendre que la liste des utilisateurs soit chargée (resource async)
    await expect(page.locator('#main')).toContainText(/administration/i, { timeout: 15_000 });
    await expect(page.locator('#main')).toContainText(ACCOUNTS.superAdmin.email, { timeout: 15_000 });
    const text = await page.locator('#main').innerText();
    // les 11 onglets CRUD de l'espace super admin
    for (const label of ['Utilisateurs', 'Clubs', 'Fédérations', 'Ligues', 'Divisions', 'Joueurs', 'Équipes', 'Tournois', 'Championnats', 'Matchs', 'Actualités']) {
      expect(text).toContain(label);
    }
    // lien Administration présent dans la navigation
    await expect(page.locator('header a[href="/admin"]').first()).toHaveCount(1);
  });

  test('super admin : modifier un club recharge sa fédération dans le formulaire', async ({ page, request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const suffix = Date.now();

    // Données jetables : une fédération + un club rattaché à celle-ci.
    const fedName = `E2E Fed ${suffix}`;
    const fedRes = await request.post(`${API}/admin/federations`, {
      headers: h,
      data: { name: fedName, slug: `e2e-fed-${suffix}` },
    });
    expect(fedRes.status(), await fedRes.text()).toBe(201);
    const fedId = (await fedRes.json()).data.id;

    // Migration 0018 : le club exige un `league_id` existant.
    const leagueRes = await request.post(`${API}/admin/leagues`, {
      headers: { ...h, 'Content-Type': 'application/json' },
      data: { name: `E2E Ligue ${suffix}`, federation_id: fedId },
    });
    expect(leagueRes.status(), await leagueRes.text()).toBe(201);
    const leagueId = (await leagueRes.json()).data.id;

    const clubName = `E2E Club ${suffix}`;
    const clubRes = await request.post(`${API}/admin/clubs`, {
      headers: h,
      data: {
        name: clubName,
        code: `E2E${suffix}`,
        city: 'Niort',
        league_id: leagueId,
        division_ids: [],
        federation_id: fedId,
      },
    });
    expect(clubRes.status(), await clubRes.text()).toBe(201);
    const clubId = (await clubRes.json()).data.id;

    try {
      seedSession(page, superAdmin);
      await page.goto('/admin', { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.getByRole('button', { name: 'Clubs', exact: true }).click();

      // Attendre que la ligne du club et les options du select soient chargées.
      const row = page.locator('tr', { hasText: clubName });
      await expect(row).toBeVisible({ timeout: 15_000 });
      const federationSelect = page.locator('label', { hasText: 'Fédération' }).locator('select');
      await expect(federationSelect.locator('option', { hasText: fedName })).toBeAttached({ timeout: 15_000 });

      // Clic sur « Modifier » : le formulaire doit être pré-rempli avec les
      // valeurs du club, fédération comprise (régression : elle était vidée
      // et le select restait sur « — choisir — »).
      await row.getByRole('button', { name: 'Modifier' }).click();
      await expect(federationSelect).toHaveValue(fedId, { timeout: 10_000 });
    } finally {
      await request.delete(`${API}/admin/clubs/${clubId}`, { headers: h });
      await request.delete(`${API}/admin/leagues/${leagueId}`, { headers: h });
      await request.delete(`${API}/admin/federations/${fedId}`, { headers: h });
    }
  });

  test('joueur : pas de lien Administration dans le header', async ({ page, request }) => {
    const session = await sessionFor(request, 'joueur');
    seedSession(page, session);
    await page.goto('/', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    await expect(page.locator('header a', { hasText: 'Administration' })).toHaveCount(0);
  });

  test('super admin : lien Administration aussi dans la navigation mobile (bottom nav)', async ({ page, request }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    const session = await sessionFor(request, 'superAdmin');
    seedSession(page, session);
    await page.goto('/', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    // bottom nav mobile (nav fixe) : le lien /admin y est présent
    await expect(page.locator('nav.fixed a[href="/admin"]').first()).toHaveCount(1, { timeout: 10_000 });
  });

  test('profil stocké périmé (prénom modifié après login) : resync /auth/me au chargement', async ({ page, request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const email = `e2e-stale-${Date.now()}@example.com`;
    await request.post(`${API}/auth/register`, {
      data: { email, password: 'Password123!', first_name: 'Stale', last_name: 'Role' },
    });
    const loginRes = await request.post(`${API}/auth/login`, { data: { email, password: 'Password123!' } });
    const s: any = await loginRes.json();
    const stale: Session = {
      access: s.data.token.access_token,
      refresh: s.data.token.refresh_token,
      user: JSON.stringify(s.data.user), // profil encore avec l'ancien prénom
      role: s.data.user.role,
    };
    // Modifie le prénom SANS toucher au rôle/statut -> pas de révocation de session.
    const list = await request.get(`${API}/admin/users`, {
      headers: { Authorization: `Bearer ${superAdmin.access}` },
    });
    const target = (await list.json()).data.find((u: any) => u.email === email);
    const upd = await request.put(`${API}/admin/users/${target.id}`, {
      headers: { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' },
      data: { first_name: 'Resync' },
    });
    expect(upd.status(), await upd.text()).toBe(200);

    seedSession(page, stale); // localStorage : profil périmé
    // page avec Layout (StickyHeader affiche « prénom nom »)
    await page.goto('/clubs', { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    // resync /auth/me au démarrage : le header affiche le nouveau prénom
    await expect(page.locator('body')).toContainText('Resync Role', { timeout: 15_000 });
    // et le localStorage est persisté
    const stored = await page.evaluate(() => localStorage.getItem('palet.user') ?? '');
    expect(stored).toContain('"first_name":"Resync"');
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
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const first = async (p: string, headers?: Record<string, string>): Promise<string> => {
      const r = await request.get(`${API}${p}`, { headers });
      if (!r.ok()) return '';
      const j: any = await r.json();
      const arr = j?.data?.data ?? j?.data ?? [];
      return Array.isArray(arr) && arr.length > 0 ? arr[0].id : '';
    };
    detailIds = {
      championnat: await first('/championnats'),
      competition: await first('/competitions'),
      // GET /clubs exige un compte connecté
      club: await first('/clubs', h),
      joueur: await first('/joueurs'),
      match: await first('/matchs'),
      // GET /divisions exige un compte connecté
      division: await first('/divisions', h),
    };
  });

  // Routes de détail fan+ : l'id du seed n'est connu qu'au runtime.
  // NB : /clubs/{id} n'est PAS fan+ — périmètre club (voir describe dédié).
  const detailTemplates: Array<[string, keyof typeof detailIds]> = [
    ['/championnats/', 'championnat'],
    ['/tournois/', 'competition'],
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

// ---------------------------------------------------------------------------
// Espace club : tout compte connecté voit la liste des clubs, mais hors
// rôle fédération+ seul le détail de SON propre club est accessible.
// (Les comptes e2e créés via /auth/register n'ont pas de club rattaché :
// le cas "son propre club -> 200" est couvert par les tests Rust api_clubs.rs.)
// ---------------------------------------------------------------------------

test.describe('RBAC espace club (API /clubs)', () => {
  test('GET /clubs sans token -> 401, avec un joueur -> 200 (liste complète)', async ({ request }) => {
    const ko = await request.get(`${API}/clubs`);
    expect(ko.status()).toBe(401);
    const joueur = await ensureSession(request, ACCOUNTS.joueur);
    const ok = await request.get(`${API}/clubs`, {
      headers: { Authorization: `Bearer ${joueur.access}` },
    });
    expect(ok.status(), await ok.text()).toBe(200);
    const json: any = await ok.json();
    const list = json.data.data ?? json.data;
    expect(Array.isArray(list) && list.length > 0).toBe(true);
  });

  test('GET /clubs/{id} : 401 sans token, 403 pour un joueur sans club, 200 en fédération', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const list = await request.get(`${API}/clubs`, { headers: h });
    const clubId = (await list.json()).data.data[0].id;

    const anon = await request.get(`${API}/clubs/${clubId}`);
    expect(anon.status()).toBe(401);

    const joueur = await sessionFor(request, 'joueur'); // compte sans club_id
    const ko = await request.get(`${API}/clubs/${clubId}`, {
      headers: { Authorization: `Bearer ${joueur.access}` },
    });
    expect(ko.status(), await ko.text()).toBe(403);

    const federation = await sessionFor(request, 'federation');
    const ok = await request.get(`${API}/clubs/${clubId}`, {
      headers: { Authorization: `Bearer ${federation.access}` },
    });
    expect(ok.status(), await ok.text()).toBe(200);
    expect((await ok.json()).data.id).toBe(clubId);
  });

  test("issue #33 : club_id forgé à l’inscription est ignoré, détail club -> 403", async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const list = await request.get(`${API}/clubs`, { headers: h });
    const clubId = (await list.json()).data.data[0].id;

    // un fan tente de s'inscrire EN CLAIMANT un club_id et une licence
    const email = `e2e-forge-${Date.now()}@example.com`;
    const reg = await request.post(`${API}/auth/register`, {
      data: {
        email,
        password: 'Password123!',
        first_name: 'Forge',
        last_name: 'Test',
        club_id: clubId,
        license_number: '79-99999',
      },
    });
    expect(reg.status(), await reg.text()).toBe(201);
    const regJson: any = await reg.json();
    expect(regJson.data.user.role).toBe('fan');
    expect(regJson.data.user.club_id).toBeNull();
    expect(regJson.data.user.license_number).toBeNull();

    const login = await request.post(`${API}/auth/login`, {
      data: { email, password: 'Password123!' },
    });
    const session: any = await login.json();
    expect(session.data.user.club_id).toBeNull();

    const ko = await request.get(`${API}/clubs/${clubId}`, {
      headers: { Authorization: `Bearer ${session.data.token.access_token}` },
    });
    expect(ko.status(), await ko.text()).toBe(403);
  });

  test('club rattaché à son club : 200 sur le sien, 403 sur un autre', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const list = await request.get(`${API}/clubs`, { headers: h });
    const clubs: any[] = (await list.json()).data.data;
    const monClub = clubs[0].id;
    const autre = clubs.length > 1 ? clubs[1].id : clubs[0].id;

    const session = await sessionForClub(request, monClub);
    expect(JSON.parse(session.user).club_id).toBe(monClub);
    const ch = { Authorization: `Bearer ${session.access}` };

    const ok = await request.get(`${API}/clubs/${monClub}`, { headers: ch });
    expect(ok.status(), await ok.text()).toBe(200);

    const ko = await request.get(`${API}/clubs/${autre}`, { headers: ch });
    expect(ko.status(), await ko.text()).toBe(403);

    // club_id hors rôle club -> 400 (réservé au rôle club)
    const users = (await (await request.get(`${API}/admin/users`, { headers: h })).json()).data;
    const joueur = users.find((u: any) => u.email === ACCOUNTS.joueur.email);
    const bad = await request.patch(`${API}/admin/users/${joueur.id}/role`, {
      headers: h,
      data: { role: 'joueur', club_id: monClub },
    });
    expect(bad.status()).toBe(400);
  });

  test('POST /clubs avec un joueur -> 403 (gestion réservée à la fédération+)', async ({ request }) => {
    const joueur = await sessionFor(request, 'joueur');
    const res = await request.post(`${API}/clubs`, {
      headers: { Authorization: `Bearer ${joueur.access}`, 'Content-Type': 'application/json' },
      data: { name: 'Club Interdit', code: 'INT', city: 'Niort', league_id: '00000000-0000-0000-0000-000000000000', division_ids: [], federation_id: '00000000-0000-0000-0000-000000000000' },
    });
    expect(res.status()).toBe(403);
  });
});

test.describe('garde de route /clubs/{id} (périmètre club)', () => {
  test('anonyme -> /federation, joueur sans club -> /clubs, fédération -> accès', async ({ page, request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const list = await request.get(`${API}/clubs`, { headers: h });
    const clubId = (await list.json()).data.data[0].id;
    const route = `/clubs/${clubId}`;

    // anonyme : redirection vers la page publique /federation
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/federation$/, { timeout: 20_000 });

    // joueur sans club rattaché : redirection vers la liste /clubs
    const joueur = await sessionFor(request, 'joueur');
    seedSession(page, joueur);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForURL(/\/clubs$/, { timeout: 20_000 });

    // fédération : accès au détail de n'importe quel club
    const federation = await sessionFor(request, 'federation');
    seedSession(page, federation);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(new URL(page.url()).pathname).toBe(route);

    // responsable de club rattaché : accès à SON club, redirection sur un autre
    const clubs: any[] = (await list.json()).data.data;
    const autreId = clubs.length > 1 ? clubs[1].id : clubId;
    const clubSession = await sessionForClub(request, clubId);
    seedSession(page, clubSession);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    expect(new URL(page.url()).pathname).toBe(route);
    if (autreId !== clubId) {
      await page.goto(`/clubs/${autreId}`, { waitUntil: 'domcontentloaded', timeout: 30_000 });
      await page.waitForURL(/\/clubs$/, { timeout: 20_000 });
    }
  });
});

// ---------------------------------------------------------------------------
// Espace fédéral (API /divisions) : lecture pour tout compte connecté,
// gestion (POST/DELETE) réservée à la fédération+.
// ---------------------------------------------------------------------------

test.describe('issue #34 : suspension révoque l\'accès immédiat (access token relu en base)', () => {
  test('compte suspendu -> 401 sur route protégée + refresh révoqué, réactivé -> 200', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };

    // compte jetable
    const email = `e2e-suspend-${Date.now()}@example.com`;
    await request.post(`${API}/auth/register`, {
      data: { email, password: 'Password123!', first_name: 'Sus', last_name: 'Pended' },
    });
    const login = await request.post(`${API}/auth/login`, {
      data: { email, password: 'Password123!' },
    });
    const session: any = await login.json();
    const token = session.data.token.access_token;
    const refresh = session.data.token.refresh_token;
    const userId = session.data.user.id;
    const th = { Authorization: `Bearer ${token}` };

    // compte actif : la route protégée répond 200
    const ok = await request.get(`${API}/divisions`, { headers: th });
    expect(ok.status(), await ok.text()).toBe(200);

    // suspension par le super admin
    const susp = await request.patch(`${API}/admin/users/${userId}/status`, {
      headers: h,
      data: { status: 'suspended' },
    });
    expect(susp.status()).toBe(200);

    // le MÊME access token (émis avant) est désormais refusé partout
    const ko = await request.get(`${API}/divisions`, { headers: th });
    expect(ko.status(), await ko.text()).toBe(401);
    const koClubs = await request.get(`${API}/clubs`, { headers: th });
    expect(koClubs.status()).toBe(401);
    // et le refresh token est révoqué aussi
    const koRefresh = await request.post(`${API}/auth/refresh`, { data: { refresh_token: refresh } });
    expect(koRefresh.status()).toBe(401);
    // login bloqué tant que suspendu
    const koLogin = await request.post(`${API}/auth/login`, { data: { email, password: 'Password123!' } });
    expect(koLogin.status()).toBe(401);

    // réactivation : l'ancien access token remarche (statut relu en base)
    const react = await request.patch(`${API}/admin/users/${userId}/status`, {
      headers: h,
      data: { status: 'active' },
    });
    expect(react.status()).toBe(200);
    const ok2 = await request.get(`${API}/divisions`, { headers: th });
    expect(ok2.status(), await ok2.text()).toBe(200);
  });

  test('changement de rôle effectif immédiatement sur un ancien access token', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };

    const email = `e2e-promote-${Date.now()}@example.com`;
    await request.post(`${API}/auth/register`, {
      data: { email, password: 'Password123!', first_name: 'Pro', last_name: 'Mote' },
    });
    const login = await request.post(`${API}/auth/login`, {
      data: { email, password: 'Password123!' },
    });
    const session: any = await login.json();
    const token = session.data.token.access_token;
    const userId = session.data.user.id;

    // fan : POST /divisions (réservé fédération+) -> 403
    const before = await request.post(`${API}/divisions`, {
      headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
      data: { name: `E2E34${Date.now() % 100000}`, league_id: '00000000-0000-0000-0000-000000000000', season: '2026-2027' },
    });
    expect(before.status()).toBe(403);

    // promotion en fédération : l'ancien token (rôle resynchronisé en base) passe
    const promo = await request.patch(`${API}/admin/users/${userId}/role`, {
      headers: h,
      data: { role: 'federation' },
    });
    expect(promo.status()).toBe(200);
    // Migration 0018 : la création exige un `league_id` existant.
    const leagueId = await ensureLeagueId(request, h);
    const after = await request.post(`${API}/divisions`, {
      headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' },
      data: { name: `E2E34${Date.now() % 100000}`, league_id: leagueId, season: '2026-2027' },
    });
    expect(after.status(), await after.text()).toBeLessThan(300);
    // Nettoyage : la division créée puis la ligue si elle a été créée à la volée.
    const created = (await after.json()).data;
    await request.delete(`${API}/divisions/${created.id}`, {
      headers: { Authorization: `Bearer ${token}` },
    });
  });
});

test.describe('RBAC espace fédéral (API /divisions)', () => {
  test('GET /divisions et /divisions/{id} : 401 sans token, 200 avec un joueur', async ({ request }) => {
    const ko = await request.get(`${API}/divisions`);
    expect(ko.status()).toBe(401);

    const joueur = await sessionFor(request, 'joueur');
    const h = { Authorization: `Bearer ${joueur.access}` };
    const list = await request.get(`${API}/divisions`, { headers: h });
    expect(list.status(), await list.text()).toBe(200);
    const divisions: any[] = (await list.json()).data;
    expect(Array.isArray(divisions)).toBe(true);

    if (divisions.length > 0) {
      const detail = await request.get(`${API}/divisions/${divisions[0].id}`, { headers: h });
      expect(detail.status(), await detail.text()).toBe(200);
      const detailKo = await request.get(`${API}/divisions/${divisions[0].id}`);
      expect(detailKo.status()).toBe(401);
    }
  });

  test('POST /divisions et DELETE /divisions/{id} avec un joueur -> 403', async ({ request }) => {
    const joueur = await sessionFor(request, 'joueur');
    const h = { Authorization: `Bearer ${joueur.access}` };
    const post = await request.post(`${API}/divisions`, {
      headers: { ...h, 'Content-Type': 'application/json' },
      data: { name: `E2E${Date.now() % 100000}`, league_id: '00000000-0000-0000-0000-000000000000', season: '2026-2027' },
    });
    expect(post.status(), await post.text()).toBe(403);

    const del = await request.delete(`${API}/divisions/00000000-0000-0000-0000-000000000000`, { headers: h });
    expect(del.status()).toBe(403);
  });
});

// ---------------------------------------------------------------------------
// Issue #35 : cycle de vie des matchs sans validation (création, manches,
// complétion, PUT) -> pré-checks métier avant toute écriture.
// ---------------------------------------------------------------------------

async function seedCompetitionAndTeams(request: APIRequestContext) {
  // Le payload envoie competition_type: 'championship' : l'id doit venir de
  // /championnats (table championships), pas de /competitions (tournois & co),
  // sinon le trigger d'intégrité référentielle (migration 0015) bloque l'insert.
  const champRes = await request.get(`${API}/championnats`);
  const champJson: any = await champRes.json();
  const championnats: any[] = champJson?.data?.data ?? champJson?.data ?? [];
  const teamsRes = await request.get(`${API}/equipes`);
  const teamsJson: any = await teamsRes.json();
  const teams: any[] = teamsJson?.data?.data ?? teamsJson?.data ?? [];
  return { competitionId: championnats[0]?.id, teamIds: teams.map((t: any) => t.id) };
}

function matchPayload(competitionId: string, team1: string, team2: string, bestOf?: number) {
  return {
    competition_id: competitionId,
    competition_type: 'championship',
    team1_id: team1,
    team2_id: team2,
    date: '2026-06-01T15:00:00Z',
    location: 'Terrain E2E',
    journee: 1,
    phase: 'aller',
    round: 'J1',
    best_of: bestOf ?? 13,
  };
}

test.describe('issue #35 : validation du cycle de vie des matchs', () => {
  test('création invalide -> 400/404 (self-match, best_of, ids inconnus), valide -> 201', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const { competitionId, teamIds } = await seedCompetitionAndTeams(request);
    expect(competitionId).toBeTruthy();
    expect(teamIds.length).toBeGreaterThanOrEqual(2);
    const [t1, t2] = teamIds;

    // self-match (team1 == team2) -> 400
    let res = await request.post(`${API}/matchs`, { headers: h, data: matchPayload(competitionId, t1, t1) });
    expect(res.status(), await res.text()).toBe(400);

    // best_of hors {13, 15} -> 400
    res = await request.post(`${API}/matchs`, { headers: h, data: matchPayload(competitionId, t1, t2, 7) });
    expect(res.status(), await res.text()).toBe(400);

    // compétition inconnue -> 404
    res = await request.post(`${API}/matchs`, { headers: h, data: matchPayload('00000000-0000-0000-0000-000000000000', t1, t2) });
    expect(res.status(), await res.text()).toBe(404);

    // équipe inconnue -> 404
    res = await request.post(`${API}/matchs`, { headers: h, data: matchPayload(competitionId, t1, '00000000-0000-0000-0000-000000000000') });
    expect(res.status(), await res.text()).toBe(404);

    // création valide -> 201
    res = await request.post(`${API}/matchs`, { headers: h, data: matchPayload(competitionId, t1, t2) });
    expect(res.status(), await res.text()).toBe(201);
    const json: any = await res.json();
    expect(json.success).toBe(true);
    expect(json.data.status).toBe('scheduled');
  });

  test('manches, complétion et PUT validés (statut, scores, cible, vainqueur, verrouillage)', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const { competitionId, teamIds } = await seedCompetitionAndTeams(request);
    const [t1, t2] = teamIds;

    const created = await request.post(`${API}/matchs`, { headers: h, data: matchPayload(competitionId, t1, t2) });
    expect(created.status(), await created.text()).toBe(201);
    const matchId = (await created.json()).data.id;

    // manche sur un match encore programmé -> 400
    let res = await request.post(`${API}/matchs/${matchId}/manche`, {
      headers: h,
      data: { team1_score: 5, team2_score: 1, current_manche: 0 },
    });
    expect(res.status(), await res.text()).toBe(400);

    // démarrage -> 200, puis double démarrage -> 400
    res = await request.post(`${API}/matchs/${matchId}/start`, { headers: h });
    expect(res.status(), await res.text()).toBe(200);
    res = await request.post(`${API}/matchs/${matchId}/start`, { headers: h });
    expect(res.status(), await res.text()).toBe(400);

    // complétion avant la cible atteinte -> 400
    res = await request.post(`${API}/matchs/${matchId}/complete?winner=team1`, { headers: h });
    expect(res.status(), await res.text()).toBe(400);

    // manche 13-0 (max 6 par équipe et 6 au total) -> 400
    res = await request.post(`${API}/matchs/${matchId}/manche`, {
      headers: h,
      data: { team1_score: 13, team2_score: 0, current_manche: 0 },
    });
    expect(res.status(), await res.text()).toBe(400);

    // score négatif -> 400
    res = await request.post(`${API}/matchs/${matchId}/manche`, {
      headers: h,
      data: { team1_score: -1, team2_score: 0, current_manche: 0 },
    });
    expect(res.status(), await res.text()).toBe(400);

    // numéro de manche désynchronisé -> 400
    res = await request.post(`${API}/matchs/${matchId}/manche`, {
      headers: h,
      data: { team1_score: 5, team2_score: 1, current_manche: 7 },
    });
    expect(res.status(), await res.text()).toBe(400);

    // manches valides jusqu'à la cible (13-1 pour team1)
    const manches: Array<[number, number, number]> = [[5, 1, 0], [5, 0, 1], [3, 0, 2]];
    for (const [a, b, n] of manches) {
      res = await request.post(`${API}/matchs/${matchId}/manche`, {
        headers: h,
        data: { team1_score: a, team2_score: b, current_manche: n },
      });
      expect(res.status(), await res.text()).toBe(200);
    }

    // complétion avec vainqueur incohérent (score 13-1) -> 400
    res = await request.post(`${API}/matchs/${matchId}/complete?winner=team2`, { headers: h });
    expect(res.status(), await res.text()).toBe(400);

    // complétion cohérente -> 200
    res = await request.post(`${API}/matchs/${matchId}/complete?winner=team1`, { headers: h });
    expect(res.status(), await res.text()).toBe(200);

    // vérification -> 200, puis PUT sur un match vérifié -> 400 (immutable)
    res = await request.post(`${API}/matchs/${matchId}/verify`, { headers: h });
    expect(res.status(), await res.text()).toBe(200);
    res = await request.put(`${API}/matchs/${matchId}`, { headers: h, data: { verified: false } });
    expect(res.status(), await res.text()).toBe(400);

    // PUT : retour arrière completed -> scheduled -> 400
    res = await request.put(`${API}/matchs/${matchId}`, { headers: h, data: { status: 'scheduled' } });
    expect(res.status(), await res.text()).toBe(400);
  });
});

// ---------------------------------------------------------------------------
// Feuille de match (CDSMR 79) — GET public, PUT/DELETE réservés aux officiels
// (garde OfficialUser : fédération + super admin).
// ---------------------------------------------------------------------------

test.describe('RBAC feuille de match (API /matchs/{id}/feuille)', () => {
  /// Crée un match jetable (équipes du seed) et retourne sa fiche API.
  async function createDisposableMatch(request: APIRequestContext, h: Record<string, string>) {
    const { competitionId, teamIds } = await seedCompetitionAndTeams(request);
    expect(competitionId).toBeTruthy();
    expect(teamIds.length).toBeGreaterThanOrEqual(2);
    const res = await request.post(`${API}/matchs`, {
      headers: h,
      data: matchPayload(competitionId, teamIds[0], teamIds[1]),
    });
    expect(res.status(), await res.text()).toBe(201);
    return (await res.json()).data;
  }

  function sheetPayload(match: any) {
    return {
      championnat: 'E2E RBAC',
      division: 'D1',
      date: match.date,
      journee: match.journee ?? 1,
      club_a_id: match.team1_id,
      club_b_id: match.team2_id,
      joueurs_a: [],
      joueurs_b: [],
      score_a: 13,
      score_b: 7,
    };
  }

  test('GET /matchs/{id}/feuille est public : jamais 401 sans token', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const match = await createDisposableMatch(request, h);

    // Sans token : 404 (pas de feuille) ou 200, mais jamais 401/403.
    const res = await request.get(`${API}/matchs/${match.id}/feuille`);
    expect([200, 404]).toContain(res.status());

    await request.delete(`${API}/admin/matchs/${match.id}`, { headers: h });
  });

  test('PUT /matchs/{id}/feuille : 401 sans token, 403 joueur/club, 200 fédération et super admin', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const match = await createDisposableMatch(request, h);
    const payload = sheetPayload(match);

    // 401 sans token (auth prioritaire sur la validation du body).
    const noAuth = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: { 'Content-Type': 'application/json' },
      data: payload,
    });
    expect(noAuth.status()).toBe(401);

    // 403 avec un compte joueur (rôle insuffisant).
    const joueur = await sessionFor(request, 'joueur');
    const asJoueur = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: { Authorization: `Bearer ${joueur.access}`, 'Content-Type': 'application/json' },
      data: payload,
    });
    expect(asJoueur.status(), await asJoueur.text()).toBe(403);

    // 403 avec un compte club (responsable de club n'est pas officiel).
    const club = await sessionFor(request, 'club');
    const asClub = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: { Authorization: `Bearer ${club.access}`, 'Content-Type': 'application/json' },
      data: payload,
    });
    expect(asClub.status(), await asClub.text()).toBe(403);

    // 200 avec un compte fédération (officiel).
    const federation = await sessionFor(request, 'federation');
    const asFed = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: { Authorization: `Bearer ${federation.access}`, 'Content-Type': 'application/json' },
      data: payload,
    });
    expect(asFed.status(), await asFed.text()).toBe(200);
    const fedSheet = (await asFed.json()).data;
    expect(fedSheet.championnat).toBe('E2E RBAC');

    // 200 avec super admin (upsert par-dessus la feuille de la fédération :
    // même id, car unicité sur match_id).
    const asAdmin = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: h,
      data: { ...payload, remarques: 'Maj super admin' },
    });
    expect(asAdmin.status(), await asAdmin.text()).toBe(200);
    const updated = (await asAdmin.json()).data;
    expect(updated.remarques).toBe('Maj super admin');
    expect(updated.id).toBe(fedSheet.id);

    // Nettoyage : la feuille part en CASCADE avec le match.
    await request.delete(`${API}/admin/matchs/${match.id}`, { headers: h });
  });

  test('DELETE /matchs/{id}/feuille : 401 sans token, 403 joueur, 200 fédération', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const match = await createDisposableMatch(request, h);

    // Crée une feuille (super admin) pour pouvoir la supprimer.
    const put = await request.put(`${API}/matchs/${match.id}/feuille`, {
      headers: h,
      data: sheetPayload(match),
    });
    expect(put.status(), await put.text()).toBe(200);

    // 401 sans token.
    const noAuth = await request.delete(`${API}/matchs/${match.id}/feuille`);
    expect(noAuth.status()).toBe(401);

    // 403 avec un compte joueur.
    const joueur = await sessionFor(request, 'joueur');
    const asJoueur = await request.delete(`${API}/matchs/${match.id}/feuille`, {
      headers: { Authorization: `Bearer ${joueur.access}` },
    });
    expect(asJoueur.status(), await asJoueur.text()).toBe(403);

    // 200 avec un compte fédération.
    const federation = await sessionFor(request, 'federation');
    const asFed = await request.delete(`${API}/matchs/${match.id}/feuille`, {
      headers: { Authorization: `Bearer ${federation.access}` },
    });
    expect(asFed.status(), await asFed.text()).toBe(200);

    // La feuille est bien partie : GET -> 404.
    const get = await request.get(`${API}/matchs/${match.id}/feuille`);
    expect(get.status()).toBe(404);

    await request.delete(`${API}/admin/matchs/${match.id}`, { headers: h });
  });

  test('UI /matchs/{id}/feuille : bouton d\'édition visible en fédération, masqué en joueur', async ({ page, request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}`, 'Content-Type': 'application/json' };
    const match = await createDisposableMatch(request, h);
    const route = `/matchs/${match.id}/feuille`;

    // Officiel (fédération) : la page propose de remplir la feuille.
    const federation = await sessionFor(request, 'federation');
    seedSession(page, federation);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    await expect(
      page.getByRole('button', { name: /feuille de match/i }),
      'fédération : bouton de rédaction visible',
    ).toBeVisible({ timeout: 15_000 });

    // Joueur : consultation seule, pas de bouton d'édition.
    const joueur = await sessionFor(request, 'joueur');
    seedSession(page, joueur);
    await page.goto(route, { waitUntil: 'domcontentloaded', timeout: 30_000 });
    await page.waitForSelector('#main *', { timeout: 20_000 });
    await expect(page.locator('#main')).toContainText('Feuille de Match');
    await expect(
      page.getByRole('button', { name: /feuille de match/i }),
      'joueur : pas de bouton de rédaction',
    ).toHaveCount(0);

    await request.delete(`${API}/admin/matchs/${match.id}`, { headers: h });
  });
});
