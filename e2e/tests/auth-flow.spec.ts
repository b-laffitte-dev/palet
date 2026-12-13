import { test, expect } from '@playwright/test';

// Flux d'auth via l'UI : connexion valide, mauvais mot de passe, inscription.
const API = process.env.E2E_API_URL ?? 'http://localhost:3000';
const TEST_EMAIL = 'test.e2e@example.com';
const TEST_PASSWORD = 'Password123!';

test.beforeAll(async ({ request }) => {
  // s'assurer que le compte de test existe (idempotent)
  await request.post(`${API}/auth/register`, {
    data: {
      email: TEST_EMAIL,
      password: TEST_PASSWORD,
      first_name: 'Test',
      last_name: 'E2E',
    },
  });
});

test('connexion valide -> redirection / et /mon-compte affiche le profil', async ({ page }) => {
  await page.goto('/connexion');
  await page.getByLabel(/Email/i).fill(TEST_EMAIL);
  await page.getByLabel(/Mot de passe/i).fill(TEST_PASSWORD);
  await page.getByRole('button', { name: 'Se connecter' }).click();
  await page.waitForURL(/\/$/, { timeout: 15_000 });
  await page.goto('/mon-compte');
  await page.waitForSelector('#main *', { timeout: 15_000 });
  await page.waitForTimeout(1_500);
  const text = await page.locator('#main').innerText();
  expect(text).toContain(TEST_EMAIL);
  expect(text).toContain('Test');
});

test('mauvais mot de passe -> message d\'erreur affiché, pas de redirection', async ({ page }) => {
  await page.goto('/connexion');
  await page.getByLabel(/Email/i).fill(TEST_EMAIL);
  await page.getByLabel(/Mot de passe/i).fill('MauvaisMot2Passe!');
  await page.getByRole('button', { name: 'Se connecter' }).click();
  await page.waitForSelector('.page-error', { timeout: 15_000 });
  const err = await page.locator('.page-error').innerText();
  console.log('erreur affichée:', err);
  // issue #38 : message métier du backend, pas le brut "HTTP 401 for <url>: {...}"
  expect(err).toContain('Identifiants invalides');
  expect(err).not.toContain('HTTP');
  expect(err).not.toContain('localhost');
  expect(page.url()).toContain('/connexion');
});

test('inscription via le formulaire -> compte créé et connecté', async ({ page, request }) => {
  const email = `e2e-${Date.now()}@example.com`;
  await page.goto('/inscription');
  await page.getByLabel(/Prénom/i).fill('Jean');
  await page.getByLabel(/^Nom/i).fill('Dupont');
  await page.getByLabel(/Email/i).fill(email);
  await page.getByLabel(/Mot de passe/i).first().fill('Password123!');
  await page.getByLabel(/Confirmer/i).fill('Password123!');
  await page.getByRole('button', { name: /Créer mon compte/i }).click();
  await page.waitForURL(/\/$/, { timeout: 15_000 });
  // le compte existe côté API, avec le rôle par défaut 'fan' (hiérarchie RBAC :
  // l'inscription crée un fan, le rôle joueur est attribué via l'admin)
  const login = await request.post(`${API}/auth/login`, {
    data: { email, password: 'Password123!' },
  });
  expect(login.ok(), `login API après inscription UI: ${await login.text()}`).toBeTruthy();
  const loginJson: any = await login.json();
  expect(loginJson.data.user.role).toBe('fan');
});

test('inscription avec un email déjà pris -> message métier 409, pas de brut HTTP', async ({ page }) => {
  await page.goto('/inscription');
  await page.getByLabel(/Prénom/i).fill('Test');
  await page.getByLabel(/^Nom/i).fill('E2E');
  await page.getByLabel(/Email/i).fill(TEST_EMAIL); // compte créé dans beforeAll
  await page.getByLabel(/Mot de passe/i).first().fill(TEST_PASSWORD);
  await page.getByLabel(/Confirmer/i).fill(TEST_PASSWORD);
  await page.getByRole('button', { name: /Créer mon compte/i }).click();
  await page.waitForSelector('.page-error', { timeout: 15_000 });
  const err = await page.locator('.page-error').innerText();
  console.log('erreur doublon affichée:', err);
  // issue #38 : "Un compte existe déjà..." du backend, sans "HTTP 409" ni URL interne
  expect(err).toContain('existe déjà');
  expect(err).not.toContain('HTTP');
  expect(err).not.toContain('localhost');
  expect(page.url()).toContain('/inscription');
});

test('inscription avec un email invalide (user@localhost, sans point) -> erreur côté formulaire', async ({ page }) => {
  await page.goto('/inscription');
  await page.getByLabel(/Prénom/i).fill('Jean');
  await page.getByLabel(/^Nom/i).fill('Dupont');
  // NB : un <input type=email> avec "xss<script>@..." est bloqué nativement par
  // le navigateur (pas d'événement submit) ; on prend un email que le navigateur
  // accepte mais que la validation stricte (API + formulaire) rejette.
  await page.getByLabel(/Email/i).fill('user@localhost');
  await page.getByLabel(/Mot de passe/i).first().fill('Password123!');
  await page.getByLabel(/Confirmer/i).fill('Password123!');
  await page.getByRole('button', { name: /Créer mon compte/i }).click();
  await page.waitForSelector('.page-error', { timeout: 10_000 });
  const err = await page.locator('.page-error').innerText();
  console.log('erreur email invalide affichée:', err);
  // issue #41 : rejeté dès le formulaire (validation partagée avec l'API)
  expect(err).toContain('email invalide');
  expect(page.url()).toContain('/inscription');
});

test('inscription avec mots de passe différents -> erreur de validation', async ({ page }) => {
  await page.goto('/inscription');
  await page.getByLabel(/Prénom/i).fill('Jean');
  await page.getByLabel(/^Nom/i).fill('Dupont');
  await page.getByLabel(/Email/i).fill(`e2e-mismatch-${Date.now()}@example.com`);
  await page.getByLabel(/Mot de passe/i).first().fill('Password123!');
  await page.getByLabel(/Confirmer/i).fill('AutreChose456!');
  await page.getByRole('button', { name: /Créer mon compte/i }).click();
  await page.waitForSelector('.page-error', { timeout: 10_000 });
  const err = await page.locator('.page-error').innerText();
  console.log('erreur validation:', err);
  expect(page.url()).toContain('/inscription');
});
