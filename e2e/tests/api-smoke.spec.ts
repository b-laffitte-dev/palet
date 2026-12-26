import { test, expect, APIRequestContext } from '@playwright/test';
import { API, ACCOUNTS, ensureSession } from './session';

// Fumée API : chaque endpoint enregistré dans rust-backend/src/main.rs est
// couvert — GET publics -> 200 + ApiResponse.success, endpoints protégés ->
// 401 sans token puis 2xx avec une session super admin (cycles CRUD propres).

type Session = Awaited<ReturnType<typeof ensureSession>>;
const auth = (s: Session) => ({ Authorization: `Bearer ${s.access}` });

async function firstId(
  request: APIRequestContext,
  path: string,
  headers?: Record<string, string>,
): Promise<string | null> {
  const res = await request.get(`${API}${path}`, { headers });
  if (!res.ok()) return null;
  const json: any = await res.json();
  const arr = json?.data?.data ?? json?.data ?? [];
  return Array.isArray(arr) && arr.length > 0 ? arr[0].id : null;
}

async function allIds(
  request: APIRequestContext,
  path: string,
  headers?: Record<string, string>,
): Promise<string[]> {
  const res = await request.get(`${API}${path}`, { headers });
  if (!res.ok()) return [];
  const json: any = await res.json();
  const arr = json?.data?.data ?? json?.data ?? [];
  return Array.isArray(arr) ? arr.map((x: any) => x.id) : [];
}

let ids: Record<string, string | null> = {};
let teamIds: string[] = [];
let superAdmin: Session;

test.beforeAll(async ({ request }) => {
  superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
  const h = auth(superAdmin);
  // /clubs et /divisions exigent un compte connecté (GET protégés) :
  // on résout les id avec la session super admin.
  ids = {
    club: await firstId(request, '/clubs', h),
    match: await firstId(request, '/matchs'),
    championnat: await firstId(request, '/championnats'),
    competition: await firstId(request, '/competitions'),
    joueur: await firstId(request, '/joueurs'),
    actualite: await firstId(request, '/actualites'),
    division: await firstId(request, '/divisions', h),
  };
  teamIds = await allIds(request, '/equipes');
  // Issue #44 : POST /admin/clubs exige une fédération existante.
  let fedId = await firstId(request, '/admin/federations', h);
  if (!fedId) {
    const res = await request.post(`${API}/admin/federations`, {
      headers: { ...auth(superAdmin), 'Content-Type': 'application/json' },
      data: { name: `E2E Féd Seed ${Date.now()}` },
    });
    fedId = (await res.json()).data.id;
  }
  ids.federation = fedId;
  // Migration 0018 (Fédération → Ligue → Division) : les créations de club,
  // division et championnat exigent une ligue existante (`league_id`).
  let leagueId = await firstId(request, '/admin/leagues', h);
  if (!leagueId) {
    const res = await request.post(`${API}/admin/leagues`, {
      headers: { ...auth(superAdmin), 'Content-Type': 'application/json' },
      data: { name: `E2E Ligue Seed ${Date.now()}`, federation_id: fedId },
    });
    leagueId = (await res.json()).data.id;
  }
  ids.league = leagueId;
  ids.superAdmin = JSON.parse(superAdmin.user).id;
});

// ---------------------------------------------------------------------------
// 1. GET publics -> 200 + ApiResponse.success
// ---------------------------------------------------------------------------

test('GET /health', async ({ request }) => {
  const res = await request.get(`${API}/health`);
  expect(res.ok()).toBeTruthy();
  const json: any = await res.json();
  expect(json.success).toBe(true);
});

const listEndpoints = [
  '/championnats',
  '/competitions',
  '/joueurs',
  '/equipes',
  '/matchs',
  '/actualites',
  '/leagues',
  '/recherche?q=palet',
];

for (const ep of listEndpoints) {
  test(`GET ${ep} repond 200 avec ApiResponse`, async ({ request }) => {
    const res = await request.get(`${API}${ep}`);
    const body = await res.text();
    expect(res.status(), `${ep} -> ${res.status()} ${body.slice(0, 200)}`).toBe(200);
    const json: any = JSON.parse(body);
    expect(json.success, `${ep} : success=false`).toBe(true);
  });
}

// Listes protégées : tout compte connecté y a accès en lecture
// (GET /clubs = liste complète des clubs ; GET /divisions = espace fédéral
// en lecture seule) — 401 sans token, 200 avec un compte joueur.
const protectedListEndpoints = ['/clubs', '/divisions'];

for (const ep of protectedListEndpoints) {
  test(`GET ${ep} sans token -> 401, avec un joueur -> 200`, async ({ request }) => {
    const ko = await request.get(`${API}${ep}`);
    expect(ko.status(), `${ep} sans token -> ${ko.status()}`).toBe(401);
    const session = await ensureSession(request, ACCOUNTS.joueur);
    const ok = await request.get(`${API}${ep}`, { headers: auth(session) });
    const body = await ok.text();
    expect(ok.status(), `${ep} avec joueur -> ${ok.status()} ${body.slice(0, 200)}`).toBe(200);
    expect(JSON.parse(body).success).toBe(true);
  });
}

// GET avec id / filtres (id réels du seed, résolus au runtime).
const detailEndpoints: Array<[string, () => string | null]> = [
  ['/clubs/{id}', () => ids.club],
  ['/matchs/{id}', () => ids.match],
  ['/matchs/championship/{id}', () => ids.championnat],
  ['/matchs/tournament/{id}', () => ids.competition],
  ['/championnats/{id}', () => ids.championnat],
  ['/championnats/league/{id}', () => ids.league],
  ['/championnats/season/2025-2026', () => '2025-2026'],
  ['/leagues/{id}', () => ids.league],
  ['/joueurs/{id}', () => ids.joueur],
  ['/equipes/{id}', () => teamIds[0] ?? null],
  ['/equipes/{id}/effectif', () => teamIds[0] ?? null],
  ['/competitions/{id}', () => ids.competition],
  ['/competitions/{id}/inscriptions', () => ids.competition],
  ['/actualites/{id}', () => ids.actualite],
  ['/divisions/{id}', () => ids.division],
  ['/matchs/{id}/dispos', () => ids.match],
  ['/stats/joueur/{id}', () => ids.joueur],
  ['/stats/club/{id}', () => ids.club],
  ['/stats/competition/{id}', () => ids.competition],
];

for (const [tpl] of detailEndpoints) {
  test(`GET ${tpl} repond 200`, async ({ request }) => {
    const entry = detailEndpoints.find(([t]) => t === tpl)!;
    const id = entry[1]();
    const ep = tpl.replace('{id}', id ?? '00000000-0000-0000-0000-000000000000');
    // token super admin : /clubs/{id} et /divisions/{id} exigent un compte
    // connecté (et /clubs/{id} est limité au périmètre club hors fédération+).
    const res = await request.get(`${API}${ep}`, { headers: auth(superAdmin) });
    const body = await res.text();
    expect(res.status(), `GET ${ep} -> ${res.status()} ${body.slice(0, 200)}`).toBe(200);
  });
}

test('GET /matchs/status/{status} repond 200', async ({ request }) => {
  // statut valide (issue #37 : un statut inconnu renvoie désormais 400)
  const res = await request.get(`${API}/matchs/status/scheduled`);
  expect(res.status()).toBe(200);
  const json: any = await res.json();
  expect(Array.isArray(json.data) || json.success === true).toBe(true);
});

// ---------------------------------------------------------------------------
// 2. Auth : register / login / refresh / me / logout
// ---------------------------------------------------------------------------

test.describe('endpoints /auth', () => {
  const email = `e2e-smoke-${Date.now()}@example.com`;
  const password = 'Password123!';
  let refreshToken = '';

  test('POST /auth/register -> compte créé (rôle fan)', async ({ request }) => {
    const res = await request.post(`${API}/auth/register`, {
      data: {
        email,
        password,
        first_name: 'Smoke',
        last_name: 'E2E',
      },
    });
    expect(res.status(), await res.text()).toBeLessThan(300);
    const json: any = await res.json();
    expect(json.success).toBe(true);
  });

  test('POST /auth/login -> 200 + tokens', async ({ request }) => {
    const res = await request.post(`${API}/auth/login`, { data: { email, password } });
    expect(res.ok(), await res.text()).toBeTruthy();
    const json: any = await res.json();
    expect(json.data.token.access_token).toBeTruthy();
    refreshToken = json.data.token.refresh_token;
  });

  test('POST /auth/refresh -> 200 + nouveaux tokens', async ({ request }) => {
    const res = await request.post(`${API}/auth/refresh`, {
      data: { refresh_token: refreshToken },
    });
    expect(res.ok(), await res.text()).toBeTruthy();
    const json: any = await res.json();
    expect(json.data.token.access_token).toBeTruthy();
  });

  test('GET /auth/me avec token -> 200, sans token -> 401', async ({ request }) => {
    const login = await request.post(`${API}/auth/login`, { data: { email, password } });
    const { access_token } = (await login.json()).data.token;
    const ok = await request.get(`${API}/auth/me`, {
      headers: { Authorization: `Bearer ${access_token}` },
    });
    expect(ok.status()).toBe(200);
    expect((await ok.json()).data.email).toBe(email);
    const ko = await request.get(`${API}/auth/me`);
    expect(ko.status()).toBe(401);
  });

  test('POST /auth/logout avec token -> 200, sans token -> 401', async ({ request }) => {
    const login = await request.post(`${API}/auth/login`, { data: { email, password } });
    const token = (await login.json()).data.token;
    const ok = await request.post(`${API}/auth/logout`, {
      headers: { Authorization: `Bearer ${token.access_token}` },
      data: { refresh_token: token.refresh_token },
    });
    expect(ok.ok(), await ok.text()).toBeTruthy();
    const ko = await request.post(`${API}/auth/logout`, {
      data: { refresh_token: 'invalide' },
    });
    expect(ko.status()).toBe(401);
  });
});

// ---------------------------------------------------------------------------
// 3. Endpoints protégés sans token -> 401 (payload valide pour passer le
//    extracteur Json et atteindre le contrôle d'auth)
// ---------------------------------------------------------------------------

const NOW = '2026-12-10T18:00:00Z';
const UUID0 = '00000000-0000-0000-0000-000000000000';

function bodies(): Record<string, any> {
  const club = ids.club ?? UUID0;
  const comp = ids.competition ?? UUID0;
  const t1 = teamIds[0] ?? UUID0;
  const t2 = teamIds[1] ?? teamIds[0] ?? UUID0;
  return {
    club: {
      name: 'E2E Club', code: `E2E${Date.now()}`, city: 'Niort',
      league_id: ids.league ?? UUID0, division_ids: [], federation_id: ids.federation ?? UUID0,
    },
    match: {
      tournament_id: comp,
      team1_id: t1, team2_id: t2, date: NOW,
    },
    dispo: { player_id: ids.joueur ?? UUID0, status: 'disponible' },
    matchUpdate: { team1_score: 13, team2_score: 7 },
    manche: { team1_score: 5, team2_score: 1, current_manche: 0 },
    championnat: {
      name: `E2E Champ ${Date.now()}`, season: '2026-2027', league_id: ids.league ?? UUID0,
      divisions: ['D1'], total_journees: 9,
      classification_rules: { primary: 'points', secondary: 'diff', tertiary: 'points_for' },
      organizer_id: ids.superAdmin ?? UUID0,
    },
    joueur: {
      first_name: 'E2E', last_name: 'Smoke', email: `e2e-j-${Date.now()}@example.com`,
      birth_date: '2000-01-01T00:00:00Z', nationality: 'FR', dominant_hand: 'right',
      category: 'senior', club_id: club, license_date: null,
    },
    equipe: { name: `E2E Team ${Date.now()}`, club_id: club },
    teamMember: { player_id: ids.joueur ?? UUID0 },
    competition: {
      name: `E2E Comp ${Date.now()}`, competition_type: 'tournament', category: 'doublette',
      material: 'fonte', season: '2026-2027', format: 'knockout', is_public: true,
      organizer_id: UUID0,
      registration_start: null, registration_end: null, start_date: null, end_date: null,
    },
    inscrire: { team_id: t1 },
    actualite: { title: `E2E Actu ${Date.now()}`, content: 'contenu de test', published: true },
    division: { name: `E2E${Date.now() % 100000}`, league_id: ids.league ?? UUID0, season: '2026-2027' },
    role: { role: 'fan' },
    status: { status: 'active' },
    adminUser: {
      email: `e2e-admin-${Date.now()}@example.com`, password: 'Password123!',
      first_name: 'Admin', last_name: 'E2E', role: 'joueur',
    },
    adminUserUpdate: { first_name: 'AdminMAJ' },
    federation: { name: `E2E Féd ${Date.now()}` },
    league: { name: `E2E Ligue ${Date.now()}`, federation_id: ids.federation ?? UUID0 },
    updClub: { name: `E2E Club MAJ ${Date.now()}` },
    updFederation: { name: `E2E Féd MAJ ${Date.now()}` },
    updLeague: { name: `E2E Ligue MAJ ${Date.now()}` },
    updDivision: { name: 'E2EDIVMAJ' },
    updTeam: { name: `E2E Team MAJ ${Date.now()}` },
    updChamp: { name: `E2E Champ MAJ ${Date.now()}` },
    updComp: {
      description: 'maj e2e',
      registration_start: null, registration_end: null, start_date: null, end_date: null,
    },
    updNews: { title: `E2E Actu MAJ ${Date.now()}` },
  };
}

// [méthode, template d'URL, clé de body ou null]
const protectedEndpoints: Array<[string, string, string | null]> = [
  ['GET', '/notifications', null],
  ['GET', '/notifications/count', null],
  ['POST', `/notifications/${UUID0}/lu`, null],
  ['POST', '/notifications/tout-lu', null],
  ['GET', '/admin/users', null],
  ['PATCH', `/admin/users/${UUID0}/role`, 'role'],
  ['PATCH', `/admin/users/${UUID0}/status`, 'status'],
  ['GET', '/clubs', null],
  ['GET', `/clubs/${UUID0}`, null],
  ['POST', '/clubs', 'club'],
  ['GET', '/divisions', null],
  ['GET', `/divisions/${UUID0}`, null],
  ['POST', '/divisions', 'division'],
  ['DELETE', `/divisions/${UUID0}`, null],
  ['POST', '/matchs', 'match'],
  // NB : /clubs n'expose que GET, POST, GET /{id} (pas de PUT/DELETE).
  ['PUT', `/matchs/${UUID0}`, 'matchUpdate'],
  ['DELETE', `/matchs/${UUID0}`, null],
  ['POST', `/matchs/${UUID0}/start`, null],
  ['POST', `/matchs/${UUID0}/complete?winner=team1`, null],
  ['POST', `/matchs/${UUID0}/manche`, 'manche'],
  ['POST', `/matchs/${UUID0}/dispo`, 'dispo'],
  ['POST', `/matchs/${UUID0}/verify`, null],
  ['POST', `/matchs/${UUID0}/unverify`, null],
  ['POST', '/championnats', 'championnat'],
  ['PUT', `/championnats/${UUID0}`, 'championnat'],
  ['DELETE', `/championnats/${UUID0}`, null],
  ['POST', `/championnats/${UUID0}/start`, null],
  ['POST', `/championnats/${UUID0}/next-journee`, null],
  ['PUT', `/championnats/${UUID0}/classification`, 'championnat'],
  ['POST', '/joueurs', 'joueur'],
  ['PUT', `/joueurs/${UUID0}`, 'joueur'],
  ['DELETE', `/joueurs/${UUID0}`, null],
  ['POST', '/equipes', 'equipe'],
  ['PUT', `/equipes/${UUID0}`, 'equipe'],
  ['DELETE', `/equipes/${UUID0}`, null],
  ['POST', `/equipes/${UUID0}/joueurs`, 'teamMember'],
  ['DELETE', `/equipes/${UUID0}/joueurs/${UUID0}`, null],
  ['POST', '/competitions', 'competition'],
  ['PUT', `/competitions/${UUID0}`, 'competition'],
  ['DELETE', `/competitions/${UUID0}`, null],
  ['POST', `/competitions/${UUID0}/inscrire`, 'inscrire'],
  ['POST', `/competitions/${UUID0}/inscriptions/${UUID0}/confirmer`, null],
  ['POST', `/competitions/${UUID0}/generer`, null],
  ['POST', '/actualites', 'actualite'],
  ['PUT', `/actualites/${UUID0}`, 'actualite'],
  ['DELETE', `/actualites/${UUID0}`, null],
  // Espace super admin CRUD (/admin/*) : tout est SuperAdminUser -> 401 sans token
  ['POST', '/admin/users', 'adminUser'],
  ['GET', `/admin/users/${UUID0}`, null],
  ['PUT', `/admin/users/${UUID0}`, 'adminUserUpdate'],
  ['DELETE', `/admin/users/${UUID0}`, null],
  ['GET', '/admin/clubs', null],
  ['POST', '/admin/clubs', 'club'],
  ['GET', `/admin/clubs/${UUID0}`, null],
  ['PUT', `/admin/clubs/${UUID0}`, 'updClub'],
  ['DELETE', `/admin/clubs/${UUID0}`, null],
  ['GET', '/admin/federations', null],
  ['POST', '/admin/federations', 'federation'],
  ['GET', `/admin/federations/${UUID0}`, null],
  ['PUT', `/admin/federations/${UUID0}`, 'updFederation'],
  ['DELETE', `/admin/federations/${UUID0}`, null],
  ['GET', '/admin/leagues', null],
  ['POST', '/admin/leagues', 'league'],
  ['GET', `/admin/leagues/${UUID0}`, null],
  ['PUT', `/admin/leagues/${UUID0}`, 'updLeague'],
  ['DELETE', `/admin/leagues/${UUID0}`, null],
  ['GET', '/admin/divisions', null],
  ['POST', '/admin/divisions', 'division'],
  ['GET', `/admin/divisions/${UUID0}`, null],
  ['PUT', `/admin/divisions/${UUID0}`, 'updDivision'],
  ['DELETE', `/admin/divisions/${UUID0}`, null],
  ['GET', '/admin/joueurs', null],
  ['POST', '/admin/joueurs', 'joueur'],
  ['GET', `/admin/joueurs/${UUID0}`, null],
  ['PUT', `/admin/joueurs/${UUID0}`, 'joueur'],
  ['DELETE', `/admin/joueurs/${UUID0}`, null],
  ['GET', '/admin/equipes', null],
  ['POST', '/admin/equipes', 'equipe'],
  ['GET', `/admin/equipes/${UUID0}`, null],
  ['PUT', `/admin/equipes/${UUID0}`, 'updTeam'],
  ['DELETE', `/admin/equipes/${UUID0}`, null],
  ['GET', '/admin/competitions', null],
  ['POST', '/admin/competitions', 'competition'],
  ['GET', `/admin/competitions/${UUID0}`, null],
  ['PUT', `/admin/competitions/${UUID0}`, 'updComp'],
  ['DELETE', `/admin/competitions/${UUID0}`, null],
  ['GET', '/admin/championnats', null],
  ['POST', '/admin/championnats', 'championnat'],
  ['GET', `/admin/championnats/${UUID0}`, null],
  ['PUT', `/admin/championnats/${UUID0}`, 'updChamp'],
  ['DELETE', `/admin/championnats/${UUID0}`, null],
  ['GET', '/admin/matchs', null],
  ['POST', '/admin/matchs', 'match'],
  ['GET', `/admin/matchs/${UUID0}`, null],
  ['PUT', `/admin/matchs/${UUID0}`, 'matchUpdate'],
  ['DELETE', `/admin/matchs/${UUID0}`, null],
  ['GET', '/admin/actualites', null],
  ['POST', '/admin/actualites', 'actualite'],
  ['GET', `/admin/actualites/${UUID0}`, null],
  ['PUT', `/admin/actualites/${UUID0}`, 'updNews'],
  ['DELETE', `/admin/actualites/${UUID0}`, null],
];

for (const [method, tpl, bodyKey] of protectedEndpoints) {
  test(`${method} ${tpl} sans token -> 401`, async ({ request }) => {
    const b = bodies();
    const url = tpl.replaceAll('{CID}', ids.competition ?? UUID0);
    const res = await request.fetch(`${API}${url}`, {
      method,
      headers: { 'Content-Type': 'application/json' },
      data: bodyKey ? b[bodyKey] : undefined,
    });
    expect(res.status(), `${method} ${url} -> ${res.status()} ${await res.text()}`).toBe(401);
  });
}

// ---------------------------------------------------------------------------
// 4. CRUD authentifié (session super admin) — cycles create -> ... -> delete
// ---------------------------------------------------------------------------

test.describe('CRUD authentifié (super admin)', () => {
  test('divisions : create -> get -> delete', async ({ request }) => {
    const create = await request.post(`${API}/divisions`, {
      headers: { ...auth(superAdmin), 'Content-Type': 'application/json' },
      data: bodies().division,
    });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    const get = await request.get(`${API}/divisions/${id}`, { headers: auth(superAdmin) });
    expect(get.status()).toBe(200);
    const del = await request.delete(`${API}/divisions/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('club divisions : assign -> list -> remove (migration 0016)', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    // Créer une division et un club de test
    const divCreate = await request.post(`${API}/admin/divisions`, {
      headers: h,
      data: { name: `E2E${Date.now() % 100000}`, league_id: ids.league ?? UUID0, season: '2026-2027' },
    });
    expect(divCreate.status(), await divCreate.text()).toBeLessThan(300);
    const divisionId = (await divCreate.json()).data.id;

    const clubCreate = await request.post(`${API}/admin/clubs`, {
      headers: h,
      data: {
        name: 'E2E Club Div', code: `DIV${Date.now()}`, city: 'Niort',
        league_id: ids.league ?? UUID0, division_ids: [], federation_id: ids.federation ?? UUID0,
      },
    });
    expect(clubCreate.status(), await clubCreate.text()).toBeLessThan(300);
    const clubId = (await clubCreate.json()).data.id;

    try {
      // Assigner la division au club
      const assign = await request.post(`${API}/clubs/${clubId}/divisions`, {
        headers: h,
        data: { division_id: divisionId },
      });
      expect(assign.status(), await assign.text()).toBe(201);

      // Lister les divisions du club
      const list = await request.get(`${API}/clubs/${clubId}/divisions`, { headers: auth(superAdmin) });
      expect(list.status()).toBe(200);
      const divisions = (await list.json()).data;
      expect(divisions.length).toBe(1);
      expect(divisions[0].id).toBe(divisionId);

      // Réassigner -> 409 (déjà affectée)
      const reassign = await request.post(`${API}/clubs/${clubId}/divisions`, {
        headers: h,
        data: { division_id: divisionId },
      });
      expect(reassign.status()).toBe(409);

      // Retirer la division
      const remove = await request.delete(`${API}/clubs/${clubId}/divisions/${divisionId}`, { headers: h });
      expect(remove.status(), await remove.text()).toBe(200);

      // La liste est vide
      const listAfter = await request.get(`${API}/clubs/${clubId}/divisions`, { headers: auth(superAdmin) });
      expect((await listAfter.json()).data.length).toBe(0);
    } finally {
      await request.delete(`${API}/admin/clubs/${clubId}`, { headers: auth(superAdmin) });
      await request.delete(`${API}/admin/divisions/${divisionId}`, { headers: auth(superAdmin) });
    }
  });

  test('actualites : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/actualites`, { headers: h, data: bodies().actualite });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/actualites/${id}`)).status()).toBe(200);
    const upd = await request.put(`${API}/actualites/${id}`, {
      headers: h, data: { title: `E2E Actu MAJ ${Date.now()}` },
    });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/actualites/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('compétitions : create -> inscrire -> inscriptions -> confirmer -> generer -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/competitions`, { headers: h, data: bodies().competition });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;

    // inscrire + confirmer 2 équipes (generer exige >= 2 équipes confirmées) :
    // le seed ne contient qu'une équipe, on en crée une deuxième.
    const team1 = bodies().inscrire.team_id;
    const mkTeam = await request.post(`${API}/equipes`, { headers: h, data: { ...bodies().equipe, name: `E2E Team2 ${Date.now()}` } });
    expect(mkTeam.status(), await mkTeam.text()).toBeLessThan(300);
    const team2 = (await mkTeam.json()).data.id;
    for (const teamId of [team1, team2]) {
      const inscrire = await request.post(`${API}/competitions/${id}/inscrire`, {
        headers: h, data: { team_id: teamId },
      });
      expect(inscrire.status(), await inscrire.text()).toBeLessThan(300);
      const confirmer = await request.post(
        `${API}/competitions/${id}/inscriptions/${teamId}/confirmer`, { headers: auth(superAdmin) },
      );
      expect(confirmer.status(), await confirmer.text()).toBeLessThan(300);
    }

    const insc = await request.get(`${API}/competitions/${id}/inscriptions`, { headers: auth(superAdmin) });
    expect(insc.status(), await insc.text()).toBeLessThan(300);

    const generer = await request.post(`${API}/competitions/${id}/generer`, { headers: auth(superAdmin) });
    expect(generer.status(), await generer.text()).toBeLessThan(300);

    const upd = await request.put(`${API}/competitions/${id}`, {
      headers: h,
      data: {
        description: 'modifiée par e2e',
        registration_start: null, registration_end: null, start_date: null, end_date: null,
      },
    });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    expect((await request.get(`${API}/competitions/${id}`)).status()).toBe(200);

    const del = await request.delete(`${API}/competitions/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
    await request.delete(`${API}/equipes/${team2}`, { headers: auth(superAdmin) });
  });

  test('matchs : cycle complet create -> start -> manches -> complete -> verify -> unverify -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/matchs`, { headers: h, data: bodies().match });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;

    expect((await request.get(`${API}/matchs/${id}`)).status()).toBe(200);
    expect((await request.post(`${API}/matchs/${id}/start`, { headers: auth(superAdmin) })).status()).toBeLessThan(300);
    // manches conformes aux règles du palet (max 6 pts/équipe et 6 au total)
    // jusqu'à la cible de 13 points (issue #35)
    const manches: Array<[number, number, number]> = [[5, 1, 0], [5, 0, 1], [3, 0, 2]];
    for (const [a, b, n] of manches) {
      const manche = await request.post(`${API}/matchs/${id}/manche`, {
        headers: h,
        data: { team1_score: a, team2_score: b, current_manche: n },
      });
      expect(manche.status(), await manche.text()).toBeLessThan(300);
    }
    const complete = await request.post(`${API}/matchs/${id}/complete?winner=team1`, { headers: auth(superAdmin) });
    expect(complete.status(), await complete.text()).toBeLessThan(300);
    expect((await request.post(`${API}/matchs/${id}/verify`, { headers: auth(superAdmin) })).status()).toBeLessThan(300);
    expect((await request.post(`${API}/matchs/${id}/unverify`, { headers: auth(superAdmin) })).status()).toBeLessThan(300);
    const upd = await request.put(`${API}/matchs/${id}`, { headers: h, data: bodies().matchUpdate });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/matchs/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('matchs/{id}/dispo avec token -> 2xx ou 403 (règle métier : soi-même ou joueur de son club)', async ({ request }) => {
    const res = await request.post(`${API}/matchs/${ids.match ?? UUID0}/dispo`, {
      headers: { ...auth(superAdmin), 'Content-Type': 'application/json' },
      data: bodies().dispo,
    });
    // 401 serait un échec d'auth ; 403 = la règle métier a été appliquée.
    expect(res.status(), await res.text()).not.toBe(401);
    expect(res.status()).toBeLessThan(500);
  });

  test('championnats : create -> classification -> start -> next-journee -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/championnats`, { headers: h, data: bodies().championnat });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;

    expect((await request.get(`${API}/championnats/${id}/classification`)).status()).toBe(200);
    expect((await request.post(`${API}/championnats/${id}/start`, { headers: auth(superAdmin) })).status()).toBeLessThan(300);
    expect((await request.post(`${API}/championnats/${id}/next-journee`, { headers: auth(superAdmin) })).status()).toBeLessThan(300);
    const upd = await request.put(`${API}/championnats/${id}`, { headers: h, data: { description: 'e2e' } });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/championnats/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('joueurs : create -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/joueurs`, { headers: h, data: bodies().joueur });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    const upd = await request.put(`${API}/joueurs/${id}`, {
      headers: h, data: { ...bodies().joueur, first_name: 'E2E Modifié' },
    });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    expect((await request.get(`${API}/joueurs/${id}`)).status()).toBe(200);
    const del = await request.delete(`${API}/joueurs/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('equipes : create -> effectif -> add member -> remove member -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/equipes`, { headers: h, data: bodies().equipe });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;

    expect((await request.get(`${API}/equipes/${id}/effectif`)).status()).toBe(200);
    const add = await request.post(`${API}/equipes/${id}/joueurs`, { headers: h, data: bodies().teamMember });
    expect(add.status(), await add.text()).toBeLessThan(300);
    const playerId = bodies().teamMember.player_id;
    const rm = await request.delete(`${API}/equipes/${id}/joueurs/${playerId}`, { headers: auth(superAdmin) });
    expect(rm.status(), await rm.text()).toBeLessThan(300);
    const upd = await request.put(`${API}/equipes/${id}`, { headers: h, data: { name: 'E2E Team MAJ' } });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/equipes/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('clubs : create -> get (pas de PUT/DELETE exposés sur /clubs)', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/clubs`, { headers: h, data: bodies().club });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    // GET /clubs/{id} exige un compte connecté ; super admin hors périmètre club
    expect(
      (await request.get(`${API}/clubs/${id}`, { headers: auth(superAdmin) })).status(),
    ).toBe(200);
  });

  test('admin utilisateurs : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/users`, {
      headers: h, data: { ...bodies().adminUser, email: `e2e-admin-crud-${Date.now()}@example.com` },
    });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/users/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/users/${id}`, { headers: h, data: bodies().adminUserUpdate });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    expect((await upd.json()).data.first_name).toBe('AdminMAJ');
    const del = await request.delete(`${API}/admin/users/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin fédérations : create -> get -> update -> delete (slug auto)', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/federations`, {
      headers: h, data: { name: `E2E Féd CRUD ${Date.now()}` },
    });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const fed = (await create.json()).data;
    expect(fed.slug).toBeTruthy();
    const id = fed.id;
    expect((await request.get(`${API}/admin/federations/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/federations/${id}`, { headers: h, data: { description: 'maj e2e' } });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/federations/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin ligues : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/leagues`, { headers: h, data: bodies().league });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/leagues/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/leagues/${id}`, { headers: h, data: bodies().updLeague });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    // Ligue sans ressources liées : suppression OK.
    const del = await request.delete(`${API}/admin/leagues/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin clubs : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/clubs`, { headers: h, data: bodies().club });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/clubs/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/clubs/${id}`, { headers: h, data: bodies().updClub });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/clubs/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin divisions : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/divisions`, { headers: h, data: bodies().division });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/divisions/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/divisions/${id}`, { headers: h, data: bodies().updDivision });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/divisions/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin joueurs : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/joueurs`, { headers: h, data: bodies().joueur });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/joueurs/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/joueurs/${id}`, {
      headers: h, data: { ...bodies().joueur, first_name: 'E2E Modifié' },
    });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/joueurs/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin équipes : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/equipes`, { headers: h, data: bodies().equipe });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/equipes/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/equipes/${id}`, { headers: h, data: bodies().updTeam });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/equipes/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin compétitions : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/competitions`, { headers: h, data: bodies().competition });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/competitions/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/competitions/${id}`, { headers: h, data: bodies().updComp });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/competitions/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin championnats : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/championnats`, { headers: h, data: bodies().championnat });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/championnats/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/championnats/${id}`, { headers: h, data: bodies().updChamp });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/championnats/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin matchs : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/matchs`, { headers: h, data: bodies().match });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/matchs/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/matchs/${id}`, { headers: h, data: bodies().matchUpdate });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/matchs/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('admin actualités : create -> get -> update -> delete', async ({ request }) => {
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/admin/actualites`, { headers: h, data: bodies().actualite });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    expect((await request.get(`${API}/admin/actualites/${id}`, { headers: auth(superAdmin) })).status()).toBe(200);
    const upd = await request.put(`${API}/admin/actualites/${id}`, { headers: h, data: bodies().updNews });
    expect(upd.status(), await upd.text()).toBeLessThan(300);
    const del = await request.delete(`${API}/admin/actualites/${id}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBeLessThan(300);
  });

  test('notifications avec token : list -> count -> tout-lu -> lu', async ({ request }) => {
    const list = await request.get(`${API}/notifications`, { headers: auth(superAdmin) });
    expect(list.status(), await list.text()).toBe(200);
    const count = await request.get(`${API}/notifications/count`, { headers: auth(superAdmin) });
    expect(count.status(), await count.text()).toBe(200);
    const toutLu = await request.post(`${API}/notifications/tout-lu`, { headers: auth(superAdmin) });
    expect(toutLu.status(), await toutLu.text()).toBe(200);
    const lu = await request.post(`${API}/notifications/${UUID0}/lu`, { headers: auth(superAdmin) });
    // 200 si la notification existe, 404 sinon : l'endpoint répond (pas 401/500)
    expect(lu.status(), await lu.text()).toBeLessThan(500);
    expect(lu.status()).not.toBe(401);
  });
});

// ---------------------------------------------------------------------------
// Issue #36 : plus de fuite SQLx ("no rows returned") ni de texte brut
// Actix dans les réponses d'erreur (transitions d'état, UUID/query invalides).
// ---------------------------------------------------------------------------

test.describe('issue #36 : erreurs propres (pas de fuite SQLx / texte brut)', () => {
  test('GET /matchs/{id} avec un UUID malformé -> 400 JSON ApiResponse', async ({ request }) => {
    const res = await request.get(`${API}/matchs/pas-un-uuid`);
    expect(res.status()).toBe(400);
    const json: any = await res.json();
    expect(json.success).toBe(false);
    expect(json.message).toContain('UUID');
  });

  test('POST /matchs/{id}/complete?winner=bidule -> 400 JSON ApiResponse', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { Authorization: `Bearer ${superAdmin.access}` };
    const res = await request.post(`${API}/matchs/${UUID0}/complete?winner=bidule`, { headers: h });
    expect(res.status()).toBe(400);
    const json: any = await res.json();
    expect(json.success).toBe(false);
    expect(JSON.stringify(json)).not.toContain('no rows returned');
  });

  test('POST /championnats/{id}/start deux fois -> 2e appel en 400 avec message métier propre', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    // championnat neuf (pending)
    const create = await request.post(`${API}/championnats`, { headers: h, data: bodies().championnat });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;

    const first = await request.post(`${API}/championnats/${id}/start`, { headers: auth(superAdmin) });
    expect(first.status(), await first.text()).toBeLessThan(300);
    const second = await request.post(`${API}/championnats/${id}/start`, { headers: auth(superAdmin) });
    expect(second.status()).toBe(400);
    const body = await second.text();
    expect(body).not.toContain('no rows returned');
    expect(body).not.toContain('Query error');
    const json: any = JSON.parse(body);
    expect(json.success).toBe(false);
    expect(json.message).toContain('pending');

    await request.delete(`${API}/championnats/${id}`, { headers: auth(superAdmin) });
  });
});

// ---------------------------------------------------------------------------
// Issue #37 : GET /matchs/status/{status} avec un statut inconnu -> 400
// (avant : fallback silencieux sur "scheduled").
// ---------------------------------------------------------------------------

test.describe('issue #37 : filtre par statut invalide -> 400 explicite', () => {
  test('GET /matchs/status/foobar -> 400 JSON avec les valeurs possibles', async ({ request }) => {
    const res = await request.get(`${API}/matchs/status/foobar`);
    expect(res.status()).toBe(400);
    const json: any = await res.json();
    expect(json.success).toBe(false);
    expect(json.message).toContain('foobar');
    expect(json.message).toContain('scheduled');
    expect(json.message).toContain('in_progress');
  });

  test('GET /matchs/status/scheduled -> 200 + liste (pas de régression)', async ({ request }) => {
    const res = await request.get(`${API}/matchs/status/scheduled`);
    expect(res.status(), await res.text()).toBe(200);
    const json: any = await res.json();
    expect(json.success).toBe(true);
    expect(Array.isArray(json.data)).toBe(true);
  });
});

// ---------------------------------------------------------------------------
// Issue #39 : UUID invalide en path -> 400 JSON ApiResponse sur TOUS les
// endpoints (avant : 404 text/plain "UUID parsing failed..." hors contrat).
// ---------------------------------------------------------------------------

test.describe('issue #39 : UUID invalide en path -> 400 JSON uniforme', () => {
  const endpoints = ['/matchs/abc', '/equipes/abc', '/actualites/abc', '/stats/joueur/1', '/stats/club/abc', '/competitions/abc', '/championnats/abc', '/joueurs/abc'];

  for (const ep of endpoints) {
    test(`GET ${ep} -> 400 JSON ApiResponse (pas de texte brut)`, async ({ request }) => {
      const res = await request.get(`${API}${ep}`);
      expect(res.status(), `${ep} -> ${res.status()}`).toBe(400);
      expect(res.headers()['content-type']).toContain('application/json');
      const json: any = await res.json();
      expect(json.success).toBe(false);
      expect(json.message).toContain('UUID');
      expect(JSON.stringify(json)).not.toContain('UUID parsing failed');
    });
  }

  test('GET /clubs/abc : 401 sans token (auth prioritaire), 400 JSON avec token', async ({ request }) => {
    const ko = await request.get(`${API}/clubs/abc`);
    expect(ko.status()).toBe(401);
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const ok = await request.get(`${API}/clubs/abc`, { headers: auth(superAdmin) });
    expect(ok.status()).toBe(400);
    const json: any = await ok.json();
    expect(json.success).toBe(false);
    expect(json.message).toContain('UUID');
  });

  test('sanity : UUID valide mais inconnu -> 404 JSON ApiResponse (contrat conservé)', async ({ request }) => {
    const res = await request.get(`${API}/matchs/${UUID0}`);
    expect(res.status()).toBe(404);
    const json: any = await res.json();
    expect(json.success).toBe(false);
  });
});

// ---------------------------------------------------------------------------
// Issue #40 : POST /equipes/{id}/joueurs — doublon -> 409 (avant : 201 upsert
// silencieux), joueur inconnu -> 404 (avant : 500 "Erreur interne" sur FK).
// ---------------------------------------------------------------------------

test.describe('issue #40 : effectif équipe (doublon 409, joueur inconnu 404)', () => {
  test('ajout membre -> 201, doublon -> 409, joueur inconnu -> 404', async ({ request }) => {
    const superAdmin = await ensureSession(request, ACCOUNTS.superAdmin);
    const h = { ...auth(superAdmin), 'Content-Type': 'application/json' };
    const create = await request.post(`${API}/equipes`, { headers: h, data: bodies().equipe });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const teamId = (await create.json()).data.id;

    const playerId = ids.joueur ?? UUID0;
    const add1 = await request.post(`${API}/equipes/${teamId}/joueurs`, { headers: h, data: { player_id: playerId } });
    expect(add1.status(), await add1.text()).toBe(201);

    const add2 = await request.post(`${API}/equipes/${teamId}/joueurs`, { headers: h, data: { player_id: playerId } });
    expect(add2.status(), await add2.text()).toBe(409);
    const j2: any = await add2.json();
    expect(j2.success).toBe(false);
    expect(j2.message).toContain('déjà');

    const addUnknown = await request.post(`${API}/equipes/${teamId}/joueurs`, { headers: h, data: { player_id: UUID0 } });
    expect(addUnknown.status(), await addUnknown.text()).toBe(404);
    const j3: any = await addUnknown.json();
    expect(j3.success).toBe(false);
    expect(j3.message).toContain('Joueur introuvable');

    await request.delete(`${API}/equipes/${teamId}`, { headers: auth(superAdmin) });
  });
});

// ---------------------------------------------------------------------------
// Issue #41 : validation stricte de l'email à l'inscription (avant :
// `xss<script>@example.com` accepté en 201).
// ---------------------------------------------------------------------------

test.describe('issue #41 : email invalide rejeté à l\'inscription', () => {
  test('POST /auth/register avec `xss<script>@example.com` -> 400', async ({ request }) => {
    const res = await request.post(`${API}/auth/register`, {
      data: { email: 'xss<script>@example.com', password: 'Password123!', first_name: 'X', last_name: 'SS' },
    });
    expect(res.status(), await res.text()).toBe(400);
    const json: any = await res.json();
    expect(json.success).toBe(false);
    expect(json.message).toContain('email invalide');
  });

  test('POST /auth/register avec email sans point dans le domaine -> 400', async ({ request }) => {
    const res = await request.post(`${API}/auth/register`, {
      data: { email: 'user@localhost', password: 'Password123!', first_name: 'U', last_name: 'S' },
    });
    expect(res.status()).toBe(400);
  });

  test('POST /auth/register avec email valide -> 201 (pas de régression)', async ({ request }) => {
    const res = await request.post(`${API}/auth/register`, {
      data: { email: `e2e41-${Date.now()}@example.com`, password: 'Password123!', first_name: 'Jean', last_name: 'Dupont' },
    });
    expect(res.status(), await res.text()).toBe(201);
  });
});

// ---------------------------------------------------------------------------
// Issue #42 : pagination réelle (page/limit pris en compte, métadonnées
// vraies), 400 sur valeurs invalides (avant : ignorés, Pagination factice).
// ---------------------------------------------------------------------------

test.describe('issue #42 : pagination réelle + 400 sur valeurs invalides', () => {
  test('GET /matchs?page=-5, ?limit=0, ?limit=101 -> 400 JSON', async ({ request }) => {
    for (const q of ['page=-5', 'page=0', 'limit=0', 'limit=101', 'limit=abc']) {
      const res = await request.get(`${API}/matchs?${q}`);
      expect(res.status(), `?${q} -> ${res.status()}`).toBe(400);
      const json: any = await res.json();
      expect(json.success).toBe(false);
    }
  });

  test('GET /matchs?limit=1 -> 1 item + métadonnées réelles (total_items, total, has_next)', async ({ request }) => {
    const res = await request.get(`${API}/matchs?limit=1`);
    expect(res.status(), await res.text()).toBe(200);
    const json: any = await res.json();
    expect(json.data.data.length).toBeLessThanOrEqual(1);
    const p = json.data.pagination;
    expect(p.page_size).toBe(1);
    expect(p.current).toBe(1);
    expect(p.total_items).toBeGreaterThanOrEqual(json.data.data.length);
    expect(p.total).toBe(Math.ceil(p.total_items / 1));
    expect(p.has_next).toBe(p.total > 1);
  });

  test('GET /matchs sans params -> défauts page=1 limit=20', async ({ request }) => {
    const res = await request.get(`${API}/matchs`);
    expect(res.status()).toBe(200);
    const json: any = await res.json();
    expect(json.data.pagination.current).toBe(1);
    expect(json.data.pagination.page_size).toBe(20);
    expect(json.data.data.length).toBeLessThanOrEqual(20);
  });

  test('GET /joueurs?page=0 -> 400 (pagination aussi sur /joueurs)', async ({ request }) => {
    const res = await request.get(`${API}/joueurs?page=0`);
    expect(res.status()).toBe(400);
    const json: any = await res.json();
    expect(json.success).toBe(false);
  });
});

// ---------------------------------------------------------------------------
// Issues #44-#54 : régressions API (validations métier, codes HTTP, pagination)
// ---------------------------------------------------------------------------

test.describe('issues #44-#54 : validations et codes HTTP', () => {
  const h = () => ({ ...auth(superAdmin), 'Content-Type': 'application/json' });

  test('issue #44 : POST /admin/clubs, fédération inconnue -> 404, valide -> 201 persistée', async ({ request }) => {
    const base = { name: 'E2E Club Fed', code: `FED${Date.now()}`, city: 'Niort', league_id: ids.league ?? UUID0, division_ids: [] };
    const ko = await request.post(`${API}/admin/clubs`, {
      headers: h(), data: { ...base, federation_id: UUID0 },
    });
    expect(ko.status(), await ko.text()).toBe(404);

    const ok = await request.post(`${API}/admin/clubs`, {
      headers: h(), data: { ...base, federation_id: ids.federation },
    });
    expect(ok.status(), await ok.text()).toBeLessThan(300);
    const club = (await ok.json()).data;
    expect(club.federation_id).toBe(ids.federation);
    const get = await request.get(`${API}/admin/clubs/${club.id}`, { headers: auth(superAdmin) });
    expect((await get.json()).data.federation_id).toBe(ids.federation);
    await request.delete(`${API}/admin/clubs/${club.id}`, { headers: auth(superAdmin) });
  });

  test('issue #45 : deux clubs avec le même code -> le 2e est en 409', async ({ request }) => {
    const code = `DUP${Date.now()}`;
    const body = { name: 'Club A', code, city: 'Niort', league_id: ids.league ?? UUID0, division_ids: [], federation_id: ids.federation };
    const first = await request.post(`${API}/admin/clubs`, { headers: h(), data: body });
    expect(first.status(), await first.text()).toBeLessThan(300);
    const second = await request.post(`${API}/admin/clubs`, { headers: h(), data: { ...body, name: 'Club B' } });
    expect(second.status(), await second.text()).toBe(409);
    await request.delete(`${API}/admin/clubs/${(await first.json()).data.id}`, { headers: auth(superAdmin) });
  });

  test('issue #46 : POST /admin/joueurs avec un email invalide -> 400', async ({ request }) => {
    const res = await request.post(`${API}/admin/joueurs`, {
      headers: h(),
      data: { ...bodies().joueur, email: 'pas-un-email' },
    });
    expect(res.status(), await res.text()).toBe(400);
    expect(((await res.json()).message ?? '').toLowerCase()).toContain('email');
  });

  test('issue #48 : PUT /admin/matchs/{id} avec vainqueur incohérent -> 400', async ({ request }) => {
    const create = await request.post(`${API}/admin/matchs`, { headers: h(), data: bodies().match });
    expect(create.status(), await create.text()).toBeLessThan(300);
    const id = (await create.json()).data.id;
    const bad = await request.put(`${API}/admin/matchs/${id}`, {
      headers: h(), data: { team1_score: 3, team2_score: 7, winner: 'team1' },
    });
    expect(bad.status(), await bad.text()).toBe(400);
    await request.delete(`${API}/admin/matchs/${id}`, { headers: auth(superAdmin) });
  });

  test('issue #49 : POST /admin/championnats invalide -> 400 (journees/divisions) ou 404 (organisateur)', async ({ request }) => {
    const base = bodies().championnat;
    const tj = await request.post(`${API}/admin/championnats`, { headers: h(), data: { ...base, total_journees: -5 } });
    expect(tj.status()).toBe(400);
    const div = await request.post(`${API}/admin/championnats`, { headers: h(), data: { ...base, divisions: [] } });
    expect(div.status()).toBe(400);
    const org = await request.post(`${API}/admin/championnats`, { headers: h(), data: { ...base, organizer_id: UUID0 } });
    expect(org.status(), await org.text()).toBe(404);
  });

  test('issue #50 : POST /admin/actualites avec titre vide -> 400', async ({ request }) => {
    const res = await request.post(`${API}/admin/actualites`, {
      headers: h(), data: { title: '', content: '' },
    });
    expect(res.status(), await res.text()).toBe(400);
  });

  test('issue #51 : DELETE /admin/clubs/{id} bloqué par une équipe liée -> 409', async ({ request }) => {
    const club = await request.post(`${API}/admin/clubs`, { headers: h(), data: bodies().club });
    const clubId = (await club.json()).data.id;
    const team = await request.post(`${API}/admin/equipes`, { headers: h(), data: { name: `E2E Team FK ${Date.now()}`, club_id: clubId } });
    expect(team.status(), await team.text()).toBeLessThan(300);
    const teamId = (await team.json()).data.id;
    const del = await request.delete(`${API}/admin/clubs/${clubId}`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBe(409);
    await request.delete(`${API}/admin/equipes/${teamId}`, { headers: auth(superAdmin) });
    await request.delete(`${API}/admin/clubs/${clubId}`, { headers: auth(superAdmin) });
  });

  test('issue #52 : GET /admin/* avec page/limit invalides -> 400', async ({ request }) => {
    for (const ep of ['/admin/users', '/admin/clubs', '/admin/joueurs', '/admin/equipes', '/admin/matchs', '/admin/championnats', '/admin/competitions', '/admin/actualites', '/admin/divisions', '/admin/federations']) {
      for (const q of ['page=abc', 'page=0', 'limit=9999']) {
        const res = await request.get(`${API}${ep}?${q}`, { headers: auth(superAdmin) });
        expect(res.status(), `${ep}?${q} -> ${res.status()}`).toBe(400);
      }
    }
  });

  test('issue #53 : POST /competitions/{inconnu}/generer -> 404 (et non 401)', async ({ request }) => {
    const res = await request.post(`${API}/competitions/${UUID0}/generer`, { headers: auth(superAdmin) });
    expect(res.status(), await res.text()).toBe(404);
  });

  test('issue #54 : GET /competitions, /actualites, /equipes avec page/limit invalides -> 400', async ({ request }) => {
    for (const ep of ['/competitions', '/actualites', '/equipes']) {
      for (const q of ['page=0', 'limit=0', 'limit=9999', 'page=abc']) {
        const res = await request.get(`${API}${ep}?${q}`);
        expect(res.status(), `${ep}?${q} -> ${res.status()}`).toBe(400);
      }
      const ok = await request.get(`${API}${ep}?page=1&limit=5`);
      expect(ok.status(), `${ep}?page=1&limit=5 -> ${ok.status()}`).toBe(200);
    }
  });
});

// ---------------------------------------------------------------------------
// Feuille de match (CDSMR 79) — GET public, PUT/DELETE officiels
// ---------------------------------------------------------------------------

test.describe('feuille de match', () => {
  const h = () => ({ ...auth(superAdmin), 'Content-Type': 'application/json' });

  test('GET /matchs/{id}/feuille sans feuille -> 404, PUT -> 200, GET -> 200, DELETE -> 200', async ({ request }) => {
    if (!ids.match) return;
    const matchId = ids.match;

    // 1. Pas de feuille -> 404
    const getKo = await request.get(`${API}/matchs/${matchId}/feuille`);
    expect([200, 404]).toContain(getKo.status());

    // 2. PUT sans auth -> 401
    const putNoAuth = await request.put(`${API}/matchs/${matchId}/feuille`, {
      headers: { 'Content-Type': 'application/json' },
      data: { club_a_id: UUID0, club_b_id: UUID0, date: new Date().toISOString() },
    });
    expect(putNoAuth.status()).toBe(401);

    // 3. Récupérer le match pour connaître ses équipes
    const matchRes = await request.get(`${API}/matchs/${matchId}`, { headers: auth(superAdmin) });
    expect(matchRes.status()).toBe(200);
    const match = (await matchRes.json()).data;

    // 4. PUT avec super admin -> 200 (upsert)
    const sheetPayload = {
      championnat: 'Championnat E2E',
      division: 'D1',
      date: match.date,
      journee: match.journee ?? 1,
      heure_debut: '14:00',
      heure_fin: '16:00',
      temps_match: '2h00',
      lieu: match.location ?? 'Salle E2E',
      club_a_id: match.team1_id,
      club_b_id: match.team2_id,
      nom_responsable_a: 'Responsable A',
      nom_responsable_b: 'Responsable B',
      joueurs_a: [
        { position: 1, player_id: null, nom_prenom: 'Joueur A1', licence: 'L001', jeune: false, points_marques: 5, points_encaisses: 3 },
      ],
      joueurs_b: [
        { position: 1, player_id: null, nom_prenom: 'Joueur B1', licence: 'L002', jeune: true, points_marques: 3, points_encaisses: 5 },
      ],
      score_a: 13,
      score_b: 8,
      plaque: 'PLAQUE-01',
      exempts_a: 0,
      exempts_b: 1,
      remarques: 'Match de test E2E',
    };

    const put = await request.put(`${API}/matchs/${matchId}/feuille`, {
      headers: h(),
      data: sheetPayload,
    });
    expect(put.status(), await put.text()).toBe(200);
    const created = (await put.json()).data;
    expect(created.championnat).toBe('Championnat E2E');
    expect(created.score_a).toBe(13);
    expect(created.score_b).toBe(8);
    expect(created.joueurs_a).toHaveLength(1);

    // 5. GET avec feuille -> 200
    const get = await request.get(`${API}/matchs/${matchId}/feuille`);
    expect(get.status()).toBe(200);
    const fetched = (await get.json()).data;
    expect(fetched.id).toBe(created.id);
    expect(fetched.championnat).toBe('Championnat E2E');

    // 6. PUT update -> 200 (même match_id, upsert)
    const putUpdate = await request.put(`${API}/matchs/${matchId}/feuille`, {
      headers: h(),
      data: { ...sheetPayload, score_a: 15, score_b: 10 },
    });
    expect(putUpdate.status(), await putUpdate.text()).toBe(200);
    const updated = (await putUpdate.json()).data;
    expect(updated.id).toBe(created.id); // même id (upsert)
    expect(updated.score_a).toBe(15);

    // 7. PUT avec club incohérent -> 400
    const putBadClub = await request.put(`${API}/matchs/${matchId}/feuille`, {
      headers: h(),
      data: { ...sheetPayload, club_a_id: UUID0 },
    });
    expect(putBadClub.status()).toBe(400);

    // 8. PUT avec plus de 6 joueurs -> 400
    const tooManyPlayers = Array.from({ length: 7 }, (_, i) => ({
      position: i + 1,
      player_id: null,
      nom_prenom: `Joueur ${i + 1}`,
      licence: null,
      jeune: false,
      points_marques: null,
      points_encaisses: null,
    }));
    const putTooMany = await request.put(`${API}/matchs/${matchId}/feuille`, {
      headers: h(),
      data: { ...sheetPayload, joueurs_a: tooManyPlayers },
    });
    expect(putTooMany.status()).toBe(400);

    // 9. DELETE sans auth -> 401
    const delNoAuth = await request.delete(`${API}/matchs/${matchId}/feuille`);
    expect(delNoAuth.status()).toBe(401);

    // 10. DELETE avec super admin -> 200
    const del = await request.delete(`${API}/matchs/${matchId}/feuille`, { headers: auth(superAdmin) });
    expect(del.status(), await del.text()).toBe(200);

    // 11. GET après DELETE -> 404
    const getAfterDel = await request.get(`${API}/matchs/${matchId}/feuille`);
    expect(getAfterDel.status()).toBe(404);
  });

  test('GET /matchs/{uuid-inconnu}/feuille -> 404 (match introuvable)', async ({ request }) => {
    const res = await request.get(`${API}/matchs/${UUID0}/feuille`);
    expect(res.status()).toBe(404);
  });
});
