import { test, expect } from '@playwright/test';

// Coquille PWA (manifest, service worker, icônes) : servie en statique par
// `dx serve` (public_dir = public/) comme par nginx (docroot /www), donc
// indépendante du bundle WASM — testable même si /pkg/ est absent (dev).
const BASE_URL = process.env.E2E_BASE_URL ?? 'http://localhost:8081';

test.describe('PWA — coquille installable', () => {
  test('manifest.webmanifest : 200, JSON valide, champs requis, icônes accessibles', async ({ request }) => {
    const res = await request.get('/manifest.webmanifest');
    expect(res.status()).toBe(200);
    const manifest = JSON.parse(await res.text());

    expect(manifest.name).toContain('Palet');
    expect(manifest.short_name).toBeTruthy();
    expect(manifest.start_url).toBe('/');
    expect(manifest.scope).toBe('/');
    expect(manifest.display).toBe('standalone');
    // Fond du header (--pv-green-hero-a), repris par les icônes PWA.
    expect(manifest.theme_color).toBe('#0d3b2e');

    const icons = manifest.icons as { src: string; sizes: string; purpose?: string }[];
    const sizes = icons.map((i) => i.sizes);
    expect(sizes).toContain('192x192');
    expect(sizes).toContain('512x512');
    expect(icons.some((i) => i.purpose === 'maskable')).toBe(true);

    // Chaque icône référencée doit être servie (c'est un critère
    // d'installabilité Chrome : 192 + 512 réellement atteignables).
    for (const icon of icons) {
      const iconRes = await request.get(icon.src);
      expect(iconRes.status(), `icône ${icon.src}`).toBe(200);
    }
  });

  test('sw.js servi avec un gestionnaire fetch', async ({ request }) => {
    const res = await request.get('/sw.js');
    expect(res.status()).toBe(200);
    const body = await res.text();
    // `dx serve` minifie sw.js en dev (guillemets doubles) alors que nginx
    // sert le fichier source (guillemets simples) : on vérifie la présence
    // des gestionnaires, pas le style de quotes ni le formatage.
    expect(body).toMatch(/addEventListener\(["']fetch["']/);
    expect(body).toMatch(/addEventListener\(["']install["']/);
  });

  test('index.html : liens manifest/icônes et meta theme-color', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('head link[rel="manifest"]')).toHaveAttribute('href', '/manifest.webmanifest');
    await expect(page.locator('head meta[name="theme-color"]')).toHaveAttribute('content', '#0d3b2e');
    await expect(page.locator('head link[rel="apple-touch-icon"]')).toHaveAttribute('href', '/static/icons/apple-touch-icon.png');
    await expect(page.locator('head link[rel="icon"]').first()).toHaveAttribute('href', '/static/favicon.ico');
  });

  test('service worker enregistré et actif (contexte sécurisé)', async ({ page }) => {
    await page.goto('/');
    // Un SW exige un contexte sécurisé : HTTPS en prod, localhost en dev/e2e.
    const secure = await page.evaluate(() => window.isSecureContext);
    test.skip(!secure, 'service worker exige un contexte sécurisé (HTTPS ou localhost)');

    await page.waitForFunction(async () => !!(await navigator.serviceWorker.getRegistration()));
    const scope = await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.scope);
    expect(scope).toBe(`${new URL(BASE_URL).origin}/`);
  });
});
