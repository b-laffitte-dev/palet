import { test, expect, Page, APIRequestContext } from '@playwright/test';

const API = process.env.E2E_API_URL ?? 'http://localhost:3000';
const BASE_URL = process.env.E2E_BASE_URL ?? 'http://localhost:8081';
// En dev (`dx serve`, port 8081), index.html tente d'importer /pkg/palet_frontend.js
// (absent du serveur de dev) : le try/catch l'attrape, mais le navigateur logue
// quand même une erreur console. En prod (nginx, 8080), ce fichier existe et ce
// bruit ne doit PAS être filtré : un échec de chargement du bundle y est une
// vraie erreur (page blanche).
const IS_DEV_SERVER = new URL(BASE_URL).port === '8081';

interface Issues {
  consoleErrors: string[];
  pageErrors: string[];
  failedRequests: string[];
  httpErrors: string[];
}

function isDevServerNoise(text: string, url?: string): boolean {
  // Sonde /favicon.ico par défaut du navigateur (le vrai favicon est servi
  // via <link rel="icon" href="/static/favicon.ico">) : pas une erreur applicative.
  if ((url ?? '').includes('favicon')) return true;
  // Les CDN externes (Google Fonts, etc.) ne sont pas une erreur applicative.
  if ((url ?? '').includes('fonts.googleapis.com') || (url ?? '').includes('fonts.gstatic.com')) return true;
  if (text.includes('ERR_TUNNEL_CONNECTION_FAILED') || text.includes('ERR_NAME_NOT_RESOLVED') || text.includes('ERR_INTERNET_DISCONNECTED')) return true;
  if (!IS_DEV_SERVER) return false;
  return (
    text.includes('palet_frontend.js') ||
    text.includes('Failed to load module script') ||
    (url ?? '').includes('/pkg/')
  );
}

function watch(page: Page, issues: Issues, allow: RegExp[] = []) {
  // Motifs d'erreurs "attendues" (ex. 404 sur une sous-ressource pas encore
  // créée) : testés contre le texte et l'URL, pour la console et le HTTP.
  const allowed = (text: string, url?: string) =>
    allow.some((re) => re.test(text) || re.test(url ?? ''));
  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      const url = msg.location()?.url ?? '';
      // 401 = endpoint protégé sans session : géré par l'app (redirection/texte),
      // le navigateur logue la ressource mais ce n'est pas une erreur applicative.
      if (msg.text().includes('401')) return;
      if (allowed(msg.text(), url)) return;
      if (!isDevServerNoise(msg.text(), url)) issues.consoleErrors.push(`${msg.text()} [${url}]`);
    }
  });
  page.on('pageerror', (err) => issues.pageErrors.push(String(err)));
  page.on('requestfailed', (req) => {
    if (isDevServerNoise('', req.url())) return;
    if (allowed('', req.url())) return;
    issues.failedRequests.push(
      `${req.method()} ${req.url()} :: ${req.failure()?.errorText ?? 'failed'}`,
    );
  });
  page.on('response', (res) => {
    if (res.status() >= 400 && !isDevServerNoise('', res.url())) {
      const entry = `${res.status()} ${res.url()}`;
      if (allowed(entry, res.url())) return;
      issues.httpErrors.push(entry);
    }
  });
}

// ---------------------------------------------------------------------------
// Session de test : les routes protégées exigent d'être connecté (garde de
// route, voir rust-frontend/src/utils/nav.rs). On crée/récupère un compte via
// l'API puis on injecte la session dans le localStorage du navigateur, comme
// le ferait le formulaire de connexion (clés palet.*, voir services/api.rs).
// ---------------------------------------------------------------------------

const TEST_EMAIL = 'test.e2e@example.com';
const TEST_PASSWORD = 'Password123!';

interface Session {
  access: string;
  refresh: string;
  user: string;
}

async function ensureSession(request: APIRequestContext): Promise<Session> {
  // s'assurer que le compte de test existe (idempotent)
  await request.post(`${API}/auth/register`, {
    data: {
      email: TEST_EMAIL,
      password: TEST_PASSWORD,
      first_name: 'Test',
      last_name: 'E2E',
    },
  });
  const res = await request.post(`${API}/auth/login`, {
    data: { email: TEST_EMAIL, password: TEST_PASSWORD },
  });
  expect(res.ok(), `login API du compte de test: ${await res.text()}`).toBeTruthy();
  const json: any = await res.json();
  return {
    access: json.data.token.access_token,
    refresh: json.data.token.refresh_token,
    user: JSON.stringify(json.data.user),
  };
}

function seedSession(page: Page, session: Session) {
  page.addInitScript(
    ([access, refresh, user]) => {
      localStorage.setItem('palet.access_token', access);
      localStorage.setItem('palet.refresh_token', refresh);
      localStorage.setItem('palet.user', user);
    },
    [session.access, session.refresh, session.user],
  );
}

async function visit(page: Page, path: string, session: Session | null, allow: RegExp[] = []): Promise<Issues> {
  const issues: Issues = {
    consoleErrors: [],
    pageErrors: [],
    failedRequests: [],
    httpErrors: [],
  };
  watch(page, issues, allow);
  if (session) seedSession(page, session);
  await page.goto(path, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  // attendre que l'app WASM ait rendu quelque chose dans #main
  await page.waitForSelector('#main *', { timeout: 20_000 }).catch(() => {});
  // laisser les appels API asynchrones se terminer
  await page.waitForTimeout(2_500);
  return issues;
}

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

let ids: Record<string, string | null> = {};
let session: Session | null = null;

test.beforeAll(async ({ request }) => {
  ids = {
    // GET /clubs exige un compte connecté : résolu avec la session de test.
    club: await firstId(request, '/clubs', {
      Authorization: `Bearer ${(await ensureSession(request)).access}`,
    }),
    championnat: await firstId(request, '/championnats'),
    competition: await firstId(request, '/competitions'),
    joueur: await firstId(request, '/joueurs'),
    actualite: await firstId(request, '/actualites'),
    match: await firstId(request, '/matchs'),
  };
  session = await ensureSession(request);
  console.log('IDs seed utilisés :', JSON.stringify(ids));
});

async function expectPageSansErreur(page: Page, route: string, sess: Session | null = session, allow: RegExp[] = []) {
  const issues = await visit(page, route, sess, allow);

  const bodyHtml = await page.locator('#main').innerHTML();
  expect(
    bodyHtml.trim().length,
    `${route} : #main est vide (page blanche ?)`,
  ).toBeGreaterThan(50);

  // le bandeau de la home (pv-topbar) doit être présent sur toutes les pages
  await expect(
    page.locator('.pv-topbar'),
    `${route} : bandeau pv-topbar absent`,
  ).toHaveCount(1);

  // le header de la home (pv-header : logo + nav + CTA) aussi
  await expect(
    page.locator('header.pv-header'),
    `${route} : header pv-header absent`,
  ).toHaveCount(1);

  expect(
    issues.pageErrors,
    `${route} : exceptions JS non capturées`,
  ).toEqual([]);

  expect(
    issues.consoleErrors,
    `${route} : erreurs console`,
  ).toEqual([]);

  // 401 = endpoint protégé consulté sans être connecté (comportement prévu)
  const apiHttpErrors = issues.httpErrors.filter(
    (u) => !u.startsWith('401 ') && !u.includes('8081'),
  );
  expect(apiHttpErrors, `${route} : réponses HTTP >= 400`).toEqual([]);

  const apiFailed = issues.failedRequests.filter((u) => u.includes(':3000'));
  expect(apiFailed, `${route} : requêtes API ayant échoué`).toEqual([]);
}

// Routes accessibles à tout compte connecté (rôle fan+). Les routes à accès
// restreint (/mon-club = club+, /arbitrage = federation+, /admin = super admin)
// sont couvertes par tests/rbac.spec.ts avec des sessions par rôle.
const staticRoutes = [
  '/',
  '/championnats',
  '/tournois',
  '/clubs',
  '/joueurs',
  '/actualites',
  '/federation',
  '/connexion',
  '/inscription',
  '/mon-compte',
  '/notifications',
  '/recherche/palet',
  '/404',
];

for (const route of staticRoutes) {
  test(`page ${route} sans erreur`, async ({ page }) => {
    // /connexion et /inscription redirigent vers / quand on est connecté :
    // on les teste en anonyme pour couvrir la vraie page.
    const anonymous = route === '/connexion' || route === '/inscription';
    await expectPageSansErreur(page, route, anonymous ? null : session);
  });
}

// Routes de détail : déclarées par gabarit (les id du seed ne sont connus
// qu'au runtime, dans beforeAll) — chaque test lit l'id au moment de
// s'exécuter.
const detailTemplates: Array<[string, string, string]> = [
  ['championnat', '/championnats/', 'championnat'],
  ['competition', '/tournois/', 'competition'],
  ['joueur', '/joueurs/', 'joueur'],
  ['actualite', '/actualites/', 'actualite'],
];
// Note : les détails /clubs/{id} (périmètre club) et /arbitrage/{id} (fédération+)
// sont couverts par rbac.spec.ts avec des sessions par rôle.

for (const [label, prefix, idKey] of detailTemplates) {
  test(`page détail ${label} sans erreur`, async ({ page }) => {
    const id = ids[idKey];
    if (!id) return;
    await expectPageSansErreur(page, `${prefix}${id}`);
  });
}

test('page /cette-route-nexiste-pas sans erreur', async ({ page }) => {
  await expectPageSansErreur(page, '/cette-route-nexiste-pas');
});

// Feuille de match : page publique de consultation (/matchs/{id}/feuille).
test('page feuille de match sans erreur', async ({ page }) => {
  if (!ids.match) return;
  // GET /matchs/{id}/feuille répond 404 tant qu'aucune feuille n'est saisie :
  // comportement prévu (la page affiche alors un état vide via .ok() côté
  // frontend), on l'exclut des erreurs console/HTTP comme le 401.
  const feuilleAbsente = /\/matchs\/[0-9a-f-]{36}\/feuille/;
  await expectPageSansErreur(page, `/matchs/${ids.match}/feuille`, session, [feuilleAbsente]);
});

// Le blog (/actualites) : article à la une + grille de cartes + filtres.
test('blog : la liste affiche un article à la une et une grille de cartes', async ({ page }) => {
  const issues = await visit(page, '/actualites', session);
  expect(issues.pageErrors).toEqual([]);
  expect(issues.failedRequests.filter((u) => u.includes(':3000'))).toEqual([]);
  await expect(page.locator('.blog-featured')).toHaveCount(1, { timeout: 15_000 });
  expect(await page.locator('.blog-grid .blog-card').count()).toBeGreaterThan(0);
  await expect(page.locator('.blog-chips .blog-chip').first()).toBeVisible();
});

// Page article (/actualites/{id}) : titre, meta auteur/date et contenu typographié.
test('blog : la page détail rend un article avec sa meta et son contenu', async ({ page }) => {
  if (!ids.actualite) return;
  const issues = await visit(page, `/actualites/${ids.actualite}`, session);
  expect(issues.pageErrors).toEqual([]);
  await expect(page.locator('article.blog-article')).toHaveCount(1, { timeout: 15_000 });
  await expect(page.locator('.blog-article-title')).toBeVisible();
  await expect(page.locator('.blog-article-meta')).toContainText(/\d{2}\/\d{2}\/\d{4}/);
  await expect(page.locator('.blog-content')).toBeVisible();
});

test('route inconnue affiche la page 404 (catch-all, pas de page blanche)', async ({ page }) => {
  const issues = await visit(page, '/cette-route-nexiste-pas', session);
  const text = await page.locator('#main').innerText();
  console.log(`route inconnue -> contenu: ${text.slice(0, 200)}`);
  expect(issues.pageErrors).toEqual([]);
  expect(text).toContain('404');
  expect(text).not.toContain('Failed to parse route');
});

test('visiteur anonyme : une route protégée redirige vers /federation', async ({ page }) => {
  await page.goto('/clubs', { waitUntil: 'domcontentloaded', timeout: 30_000 });
  await page.waitForURL(/\/federation$/, { timeout: 20_000 });
  await page.waitForSelector('#main *', { timeout: 20_000 });
  const bodyHtml = await page.locator('#main').innerHTML();
  expect(bodyHtml.trim().length).toBeGreaterThan(50);
  await expect(page.locator('header.pv-header')).toHaveCount(1);
});

test('classement du championnat affiche les noms de clubs, pas des UUID', async ({ page }) => {
  if (!ids.championnat) return;
  const issues = await visit(page, `/championnats/${ids.championnat}`, session);
  const text = await page.locator('#main').innerText();
  expect(issues.pageErrors).toEqual([]);
  // le seed référence des id de clubs (ex. 38c14d11... = Niort Palet Club)
  expect(text).not.toMatch(/\b[0-9a-f]{8}\b/);
  expect(text).toContain('Niort');
});

test('menu actif dynamique dans le SiteHeader', async ({ page }) => {
  const cases: Array<[string, string]> = [
    ['/championnats', 'Championnat'],
    ['/tournois', 'Tournois'],
    ['/clubs', 'Clubs'],
    ['/joueurs', 'Joueurs'],
    ['/actualites', 'Blog'],
    ['/federation', 'Fédération'],
  ];
  for (const [route, label] of cases) {
    await visit(page, route, session);
    const active = page.locator('header.pv-header a.pv-nav-link.active');
    await expect(active, `${route} : exactement un lien actif attendu`).toHaveCount(1);
    expect(await active.innerText(), `${route} : menu actif`).toBe(label);
  }
  // page détail : la section parente reste active
  if (ids.club) {
    await visit(page, `/clubs/${ids.club}`, session);
    const active = page.locator('header.pv-header a.pv-nav-link.active');
    await expect(active).toHaveCount(1);
    expect(await active.innerText()).toBe('Clubs');
  }
  // home : aucun lien actif
  await visit(page, '/', session);
  await expect(page.locator('header.pv-header a.pv-nav-link.active')).toHaveCount(0);
});

test('menu actif dynamique dans le Header sticky', async ({ page }) => {
  const clubsLink = () =>
    page.locator('header:not(.pv-header) nav a').filter({ hasText: 'Clubs' }).first();
  await visit(page, '/clubs', session);
  await expect(clubsLink(), '/clubs : lien Clubs actif').toHaveClass(/underline/);
  await visit(page, '/tournois', session);
  await expect(clubsLink(), '/tournois : lien Clubs inactif').not.toHaveClass(/underline/);
});

test('pas de débordement horizontal en mobile (375px)', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 });
  for (const route of ['/', '/championnats', '/clubs', '/joueurs', '/connexion']) {
    const issues = await visit(page, route, session);
    const overflow = await page.evaluate(() => {
      const el = document.scrollingElement ?? document.documentElement;
      return { scrollWidth: el.scrollWidth, clientWidth: el.clientWidth };
    });
    console.log(`${route} mobile: scrollWidth=${overflow.scrollWidth} clientWidth=${overflow.clientWidth}`);
    expect(
      overflow.scrollWidth,
      `${route} : débordement horizontal (${overflow.scrollWidth} > ${overflow.clientWidth})`,
    ).toBeLessThanOrEqual(overflow.clientWidth + 1);
    expect(issues.pageErrors, `${route} : exceptions JS`).toEqual([]);
  }
});
