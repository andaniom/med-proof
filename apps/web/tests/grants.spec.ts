import { expect, test } from "@playwright/test";
import { createClient } from "redis";
import { randomBytes } from "node:crypto";

test("a real authorization code rejects a wrong nonce and cannot be reused", async ({ page, request }) => {
  const password = process.env.MEDPROOF_LOCAL_PASSWORD;
  const api = process.env.MEDPROOF_API_URL;
  const redisUrl = process.env.MEDPROOF_REDIS_URL;
  test.skip(!password || !api || !redisUrl, "Requires the isolated local Sprint 2 environment.");
  const callback = { code: "", state: "" };
  await page.route("**/login-actions/authenticate**", async route => {
    if (route.request().method() !== "POST") { await route.continue(); return; }
    const response = await route.fetch({ maxRedirects: 0 });
    const location = response.headers()["location"];
    const url = new URL(location ?? "http://localhost/");
    callback.code = url.searchParams.get("code") ?? "";
    callback.state = url.searchParams.get("state") ?? "";
    await route.fulfill({ status: 200, contentType: "text/plain", body: "Callback intercepted for local verification." });
  });
  await page.goto("/");
  await page.getByRole("link", { name: "Continue to sign in" }).click();
  await page.locator("#username").fill("local-issuer");
  await page.locator("#password").fill(password!);
  await page.locator("#kc-login").click();
  await page.getByText("Callback intercepted for local verification.").waitFor();
  expect(Boolean(callback.code && /^[A-Za-z0-9_-]{43}$/.test(callback.state))).toBe(true);
  const client = createClient({ url: redisUrl });
  client.on("error", () => {});
  await client.connect();
  try {
    const raw = await client.getDel("mp:flow:" + callback.state);
    expect(Boolean(raw)).toBe(true);
    const flow = JSON.parse(raw!) as { verifier: string; nonce: string };
    const endpoint = api + "/api/v1/auth/login";
    const wrong = await request.post(endpoint, {
      data: { code: callback.code, code_verifier: flow.verifier, nonce: randomBytes(32).toString("base64url") },
    });
    expect(wrong.status()).toBe(401);
    const replay = await request.post(endpoint, {
      data: { code: callback.code, code_verifier: flow.verifier, nonce: flow.nonce },
    });
    expect(replay.status()).toBe(401);
  } finally {
    client.destroy();
  }
});
