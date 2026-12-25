import { test, Page, APIRequestContext } from '@playwright/test';
import { sessionFor } from './session';

// Spec d'inspection (non bloquante) : dump le texte visible de chaque page
// pour repérer les états d'erreur/vides affichés malgré des réponses 200.
const API = process.env.E2E_API_URL ?? 'http://localhost:3000';
const BASE_URL = process.env.E2E_BASE_URL ?? 'http://localhost:8081';
// Bruit spécifique au serveur de dev `dx serve` (port 8081) : index.html tente
// d'importer /pkg/palet_frontend.js (présent seulement en prod wasm-pack).
// En prod (nginx), un échec de ce chargement est une vraie erreur.
const IS_DEV_SERVER = new URL(BASE_URL).port === '8081';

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

test('inspect toutes les pages', async ({ page, request }) => {
  // ~22 routes × (goto + attente rendu + 2s) : le timeout par défaut (60s)
  // est trop juste, surtout si une page met longtemps à rendre.
  test.setTimeout(300_000);

  // Session super admin créée d'abord : GET /clubs exige un compte connecté.
  const session = await sessionFor(request, 'superAdmin');
  const authHeaders = { Authorization: `Bearer ${session.access}` };

  const ids: Record<string, string | null> = {
    club: await firstId(request, '/clubs', authHeaders),
    championnat: await firstId(request, '/championnats'),
    competition: await firstId(request, '/competitions'),
    joueur: await firstId(request, '/joueurs'),
    actualite: await firstId(request, '/actualites'),
    match: await firstId(request, '/matchs'),
  };
  const routes = [
    '/', '/championnats', '/tournois', '/clubs', '/joueurs', '/actualites',
    '/federation', '/connexion', '/inscription', '/mon-compte', '/mon-club',
    '/arbitrage', '/admin', '/notifications', '/recherche/palet', '/404',
    '/cette-route-nexiste-pas',
  ];
  if (ids.championnat) routes.push(`/championnats/${ids.championnat}`);
  if (ids.competition) routes.push(`/tournois/${ids.competition}`);
  if (ids.club) routes.push(`/clubs/${ids.club}`);
  if (ids.joueur) routes.push(`/joueurs/${ids.joueur}`);
  if (ids.actualite) routes.push(`/actualites/${ids.actualite}`);
  if (ids.match) {
    routes.push(`/arbitrage/${ids.match}`);
    routes.push(`/matchs/${ids.match}/feuille`);
  }

  // Session super admin injectée dans le localStorage : le garde de route RBAC
  // laisserait sinon les routes restreintes (/mon-club, /arbitrage, /admin)
  // rediriger vers / ou /federation.
  page.addInitScript(
    ([access, refresh, user]) => {
      localStorage.setItem('palet.access_token', access);
      localStorage.setItem('palet.refresh_token', refresh);
      localStorage.setItem('palet.user', user);
    },
    [session.access, session.refresh, session.user],
  );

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
