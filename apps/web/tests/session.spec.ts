import { expect, test, type Page } from "@playwright/test";

const password = process.env.MEDPROOF_LOCAL_PASSWORD;
const webOrigin = process.env.MEDPROOF_WEB_ORIGIN ?? "http://localhost:3000";
const username = "local-issuer";
const accountEmail = "local-issuer@example.test";

async function signIn(page: Page) {
  test.skip(!password, "Set MEDPROOF_LOCAL_PASSWORD to run real Keycloak session tests.");

  await page.goto("/");
  await page.getByRole("link", { name: /continue to sign in/i }).click();
  await expect(page.locator("#username")).toBeVisible();
  await page.locator("#username").fill(username);
  await page.locator("#password").fill(password!);
  await page.locator("#kc-login").click();

  await expect(page).toHaveURL(/\/account$/);
  await expect(page.getByRole("heading", { name: "Your account" })).toBeVisible();
  await expect(page.getByText(accountEmail)).toBeVisible();
}

function appUrl(path: string) {
  return new URL(path, webOrigin).toString();
}

test("real Keycloak login resolves the same account after session refresh", async ({ page, context }) => {
  await signIn(page);

  const sessionCookie = (await context.cookies()).find(cookie => cookie.name === "medproof-session");
  expect(sessionCookie?.httpOnly).toBe(true);
  expect(await page.evaluate(() =>
    Object.keys(localStorage).length === 0 && Object.keys(sessionStorage).length === 0,
  )).toBe(true);

  const accountId = await page.locator('[aria-label="Account details"] dd').first().innerText();

  // The local fixture issues 60 second access tokens; revisit after expiry to require refresh.
  await page.waitForTimeout(66_000);
  await page.goto("/account");
  await expect(page.getByRole("heading", { name: "Your account" })).toBeVisible();
  await expect(page.locator('[aria-label="Account details"] dd').first()).toHaveText(accountId);
  await expect(page.getByText(accountEmail)).toBeVisible();
});

test("cross-origin logout is rejected and same-origin logout ends the session", async ({ page, context }) => {
  await signIn(page);

  const rejected = await context.request.post(appUrl("/auth/logout"), {
    headers: { origin: "http://localhost:3001" },
    maxRedirects: 0,
  });
  expect(rejected.status()).toBe(403);

  await page.goto("/account");
  await expect(page.getByRole("heading", { name: "Your account" })).toBeVisible();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page).toHaveURL(new URL("/", webOrigin).toString());

  await page.goto("/account");
  await expect(page).toHaveURL(/\?error=session$/);

  await page.goto("/auth/login");
  await expect(page.locator("#username")).toBeVisible();
});

test("callback without a valid state is rejected before code exchange", async ({ context }) => {
  const response = await context.request.get(
    appUrl("/auth/callback?code=invalid&state=invalid"),
    { maxRedirects: 0 },
  );

  expect(response.status()).toBe(307);
  expect(response.headers().location).toMatch(/\/?error=session$/);
  expect((await context.cookies()).some(cookie => cookie.name === "medproof-session")).toBe(false);
});
