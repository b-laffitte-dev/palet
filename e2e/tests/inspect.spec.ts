import { test, Page, APIRequestContext } from '@playwright/test';

// Spec d'inspection (non bloquante) : dump le texte visible de chaque page
// pour repérer les états d'erreur/vides affichés malgré des réponses 200.
const API = process.env.E2E_API_URL ?? 'http://localhost:3000';
const BASE_URL = process.env.E2E_BASE_URL ?? 'http://localhost:8081';
// Bruit spécifique au serveur de dev `dx serve` (port 8081) : index.html tente
// d'importer /pkg/palet_frontend.js (présent seulement en prod wasm-pack).
// En prod (nginx), un échec de ce chargement est une vraie erreur.
const IS_DEV_SERVER = new URL(BASE_URL).port === '8081';

const TEST_EMAIL = 'test.e2e@example.com';
const TEST_PASSWORD = 'Password123!';

async function firstId(request: APIRequestContext, path: string): Promise<string | null> {
  const res = await request.get(`${API}${path}`);
  if (!res.ok()) return null;
  const json: any = await res.json();
  const arr = json?.data?.data ?? json?.data ?? [];
  return Array.isArray(arr) && arr.length > 0 ? arr[0].id : null;
}

test('inspect toutes les pages', async ({ page, request }) => {
  // ~22 routes × (goto + attente rendu + 2s) : le timeout par défaut (60s)
  // est trop juste, surtout si une page met longtemps à rendre.
  test.setTimeout(300_000);

  const ids: Record<string, string | null> = {
    club: await firstId(request, '/clubs'),
    championnat: await firstId(request, '/championnats'),
    competition: await firstId(request, '/competitions'),
    joueur: await firstId(request, '/joueurs'),
    actualite: await firstId(request, '/actualites'),
    match: await firstId(request, '/matchs'),
  };
  const routes = [
    '/', '/championnats', '/tournois', '/clubs', '/joueurs', '/actualites',
    '/federation', '/connexion', '/inscription', '/mon-compte', '/mon-club',
    '/arbitrage', '/notifications', '/recherche/palet', '/404',
    '/cette-route-nexiste-pas',
  ];
  if (ids.championnat) routes.push(`/championnats/${ids.championnat}`);
  if (ids.competition) routes.push(`/tournois/${ids.competition}`);
  if (ids.club) routes.push(`/clubs/${ids.club}`);
  if (ids.joueur) routes.push(`/joueurs/${ids.joueur}`);
  if (ids.actualite) routes.push(`/actualites/${ids.actualite}`);
  if (ids.match) routes.push(`/arbitrage/${ids.match}`);

  // Session de test injectée dans le localStorage : la plupart des pages sont
  // protégées par le garde de route et redirigeraient sinon vers /federation.
  await request.post(`${API}/auth/register`, {
    data: {
      email: TEST_EMAIL,
      password: TEST_PASSWORD,
      first_name: 'Test',
      last_name: 'E2E',
      license_number: 'LIC-E2E-1',
    },
  });
  const login = await request.post(`${API}/auth/login`, {
    data: { email: TEST_EMAIL, password: TEST_PASSWORD },
  });
  const session = login.ok() ? await login.json() : null;
  if (session) {
    page.addInitScript(
      ([data]) => {
        localStorage.setItem('palet.access_token', data.token.access_token);
        localStorage.setItem('palet.refresh_token', data.token.refresh_token);
        localStorage.setItem('palet.user', JSON.stringify(data.user));
      },
      [session.data],
    );
  }

  const consoleErrs: string[] = [];
  const httpErrs: string[] = [];
  page.on('console', (m) => {
    if (
      m.type() === 'error' &&
      !m.text().includes('401') &&
      !m.text().includes('favicon') &&
      (IS_DEV_SERVER ||
        (!m.text().includes('palet_frontend.js') &&
          !m.text().includes('Failed to load module script')))
    )
      consoleErrs.push(`${m.text()} [${m.location()?.url ?? ''}]`);
  });
  page.on('pageerror', (e) => consoleErrs.push(`PAGEERROR: ${e}`));
  page.on('response', (r) => {
    if (
      r.status() >= 400 &&
      r.status() !== 401 &&
      !r.url().includes('favicon') &&
      (IS_DEV_SERVER || !r.url().includes('/pkg/'))
    )
      httpErrs.push(`${r.status()} ${r.url()}`);
  });

  for (const route of routes) {
    await page.goto(route, { waitUntil: 'domcontentloaded' });
    await page.waitForSelector('#main *', { timeout: 15_000 }).catch(() => {});
    await page.waitForTimeout(2_000);
    const text = (await page.locator('#main').innerText()).replace(/\s+/g, ' ').trim();
    console.log(`\n=== ${route} ===\n${text.slice(0, 400)}`);
  }
  console.log('\n=== console/page errors ===\n' + (consoleErrs.join('\n') || '(aucune)'));
  console.log('\n=== http >= 400 (hors 401) ===\n' + (httpErrs.join('\n') || '(aucune)'));
});
