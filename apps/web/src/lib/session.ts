import "server-only";
import { randomBytes, createHash, timingSafeEqual } from "node:crypto";
import { cookies } from "next/headers";
import { createClient } from "redis";

type Redis = ReturnType<typeof createClient>;
const shared = globalThis as typeof globalThis & { medproofRedis?: Promise<Redis> };
const MAX_SESSION_SECONDS = 8 * 60 * 60;

export class ServiceUnavailable extends Error {}
export class InvalidSession extends Error {}

function checkedUrl(value: string | undefined, allowLocal: boolean): URL {
  if (!value) throw new ServiceUnavailable();
  let url: URL;
  try { url = new URL(value); } catch { throw new ServiceUnavailable(); }
  const local = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
  if ((url.protocol !== "https:" && !(allowLocal && local && url.protocol === "http:"))
    || url.username || url.password || url.search || url.hash) throw new ServiceUnavailable();
  return url;
}

export function config() {
  const allowLocal = process.env.MEDPROOF_WEB_ALLOW_HTTP === "true";
  const origin = checkedUrl(process.env.MEDPROOF_WEB_ORIGIN, allowLocal);
  const issuer = checkedUrl(process.env.MEDPROOF_OIDC_ISSUER, allowLocal);
  const clientId = process.env.MEDPROOF_OIDC_CLIENT_ID;
  const api = process.env.MEDPROOF_API_URL;
  if (!clientId || !api || origin.pathname !== "/") throw new ServiceUnavailable();
  let apiUrl: URL;
  try { apiUrl = new URL(api); } catch { throw new ServiceUnavailable(); }
  const localApi = ["localhost", "127.0.0.1", "[::1]"].includes(apiUrl.hostname);
  if (!(apiUrl.protocol === "https:" || (allowLocal && localApi && apiUrl.protocol === "http:"))
    || apiUrl.username || apiUrl.password
    || apiUrl.search || apiUrl.hash || apiUrl.pathname !== "/") throw new ServiceUnavailable();
  return {
    origin: origin.origin, issuer: issuer.href.replace(/\/$/, ""), clientId,
    api: apiUrl.origin, secure: origin.protocol === "https:",
  };
}

export function cookieNames() {
  const prefix = config().secure ? "__Host-" : "";
  return {
    session: prefix + "medproof-session", state: prefix + "medproof-state",
    logoutWarning: prefix + "medproof-logout-warning",
  };
}

export function cookieOptions(maxAge: number) {
  return { httpOnly: true, secure: config().secure, sameSite: "lax" as const, path: "/", maxAge };
}

export function randomValue() { return randomBytes(32).toString("base64url"); }
export function challenge(verifier: string) { return createHash("sha256").update(verifier).digest("base64url"); }
export function equal(a: string, b: string) {
  const x = Buffer.from(a), y = Buffer.from(b);
  return x.length === y.length && timingSafeEqual(x, y);
}
export function validId(value: string | undefined): value is string {
  return typeof value === "string" && /^[A-Za-z0-9_-]{43}$/.test(value);
}

export async function redis(): Promise<Redis> {
  if (!shared.medproofRedis) {
    const url = process.env.MEDPROOF_REDIS_URL;
    if (!url) throw new ServiceUnavailable();
    const allowLocal = process.env.MEDPROOF_WEB_ALLOW_HTTP === "true";
    let endpoint: URL;
    try { endpoint = new URL(url); } catch { throw new ServiceUnavailable(); }
    const local = ["localhost", "127.0.0.1", "[::1]"].includes(endpoint.hostname);
    if (!(endpoint.protocol === "rediss:" || (allowLocal && local && endpoint.protocol === "redis:"))) {
      throw new ServiceUnavailable();
    }
    const client = createClient({
      url, disableOfflineQueue: true,
      socket: { connectTimeout: 2000, reconnectStrategy: false },
    });
    client.on("error", () => { /* Errors are surfaced to callers without connection details. */ });
    client.on("end", () => { delete shared.medproofRedis; });
    shared.medproofRedis = client.connect().catch(() => {
      delete shared.medproofRedis;
      throw new ServiceUnavailable();
    });
  }
  return shared.medproofRedis;
}

type Tokens = {
  access_token: string;
  refresh_token: string;
  id_token?: string | null;
  expires_in: number;
  refresh_expires_in: number;
};
export type Session = {
  access: string; refresh: string; idToken: string;
  accessUntil: number; expires: number;
};
export type Account = { id: string; email: string | null };

function isTokens(value: unknown): value is Tokens {
  if (!value || typeof value !== "object") return false;
  const t = value as Partial<Tokens>;
  return typeof t.access_token === "string" && !!t.access_token
    && typeof t.refresh_token === "string" && !!t.refresh_token
    && (t.id_token == null || typeof t.id_token === "string")
    && Number.isSafeInteger(t.expires_in) && (t.expires_in ?? 0) > 0
    && Number.isSafeInteger(t.refresh_expires_in) && (t.refresh_expires_in ?? 0) > 0;
}

async function api<T>(path: string, body?: object, access?: string): Promise<{ status: number; data?: T }> {
  try {
    const response = await fetch(config().api + "/api/v1" + path, {
      method: body ? "POST" : "GET", cache: "no-store", redirect: "error",
      headers: {
        ...(body ? { "Content-Type": "application/json" } : {}),
        ...(access ? { Authorization: "Bearer " + access } : {}),
      },
      ...(body ? { body: JSON.stringify(body) } : {}),
      signal: AbortSignal.timeout(7000),
    });
    if (!response.ok) return { status: response.status };
    const envelope = await response.json() as { success?: boolean; data?: T };
    if (envelope.success !== true || !envelope.data) throw new ServiceUnavailable();
    return { status: response.status, data: envelope.data };
  } catch { throw new ServiceUnavailable(); }
}

export async function login(code: string, verifier: string, nonce: string) {
  const result = await api<unknown>("/auth/login", { code, code_verifier: verifier, nonce });
  if (result.status === 401) throw new InvalidSession();
  if (result.status !== 200 || !isTokens(result.data) || !result.data.id_token) throw new ServiceUnavailable();
  const tokens = result.data;
  try {
  const account = await api<Account>("/auth/me", undefined, tokens.access_token);
  if (account.status === 403 || account.status === 401) throw new InvalidSession();
  if (account.status !== 200 || !account.data?.id) throw new ServiceUnavailable();
  const now = Date.now();
  const session: Session = {
    access: tokens.access_token, refresh: tokens.refresh_token, idToken: tokens.id_token!,
    accessUntil: now + tokens.expires_in * 1000,
    expires: now + Math.min(tokens.refresh_expires_in, MAX_SESSION_SECONDS) * 1000,
  };
  const id = randomValue();
  const seconds = Math.max(1, Math.floor((session.expires - now) / 1000));
  await (await redis()).set("mp:session:" + id, JSON.stringify(session), { expiration: { type: "EX", value: seconds } });
  return { id, seconds };
  } catch (error) {
    await api("/auth/logout", { refresh_token: tokens.refresh_token }).catch(() => {});
    throw error;
  }
}

async function readSession(id: string): Promise<Session | null> {
  const raw = await (await redis()).get("mp:session:" + id);
  if (!raw) return null;
  try {
    const s = JSON.parse(raw) as Session;
    if (typeof s.access !== "string" || typeof s.refresh !== "string" || typeof s.idToken !== "string"
      || !Number.isFinite(s.expires) || !Number.isFinite(s.accessUntil) || s.expires <= Date.now()) return null;
    return s;
  } catch { return null; }
}

async function locked<T>(id: string, action: (lock: string) => Promise<T>): Promise<T> {
  const client = await redis(), key = "mp:lock:" + id, lock = randomValue();
  let acquired = false;
  for (let i = 0; i < 40; i++) {
    const result = await client.set(key, lock, { condition: "NX", expiration: { type: "PX", value: 20000 } });
    if (result === "OK") { acquired = true; break; }
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  if (!acquired) throw new ServiceUnavailable();
  try { return await action(lock); }
  finally {
    await client.eval("if redis.call('GET',KEYS[1]) == ARGV[1] then return redis.call('DEL',KEYS[1]) end return 0",
      { keys: [key], arguments: [lock] }).catch(() => {});
  }
}

async function updateLocked(id: string, lock: string, session: Session | null) {
  const ttl = session ? Math.floor((session.expires - Date.now()) / 1000) : 0;
  const value = session && ttl > 0 ? JSON.stringify(session) : "";
  const result = await (await redis()).eval(
    "if redis.call('GET',KEYS[1]) ~= ARGV[1] then return 0 end " +
    "if ARGV[2] == '' then redis.call('DEL',KEYS[2]) else redis.call('SET',KEYS[2],ARGV[2],'EX',ARGV[3]) end return 1",
    { keys: ["mp:lock:" + id, "mp:session:" + id], arguments: [lock, value, String(Math.max(1, ttl))] },
  );
  if (result !== 1) throw new ServiceUnavailable();
}

export async function currentSession(id: string, rejectedAccess?: string): Promise<Session | null> {
  if (!validId(id)) return null;
  const session = await readSession(id);
  if (!session) return null;
  if (session.accessUntil > Date.now() + 15000 && (!rejectedAccess || session.access !== rejectedAccess)) return session;
  return locked(id, async lock => {
    const latest = await readSession(id);
    if (!latest) return null;
    if (latest.accessUntil > Date.now() + 15000 && (!rejectedAccess || latest.access !== rejectedAccess)) return latest;
    const result = await api<unknown>("/auth/refresh", { refresh_token: latest.refresh });
    if (result.status === 401) { await updateLocked(id, lock, null); return null; }
    if (result.status !== 200 || !isTokens(result.data)) throw new ServiceUnavailable();
    const t = result.data, now = Date.now();
    const updated: Session = {
      access: t.access_token, refresh: t.refresh_token, idToken: latest.idToken,
      accessUntil: now + t.expires_in * 1000,
      expires: Math.min(latest.expires, now + t.refresh_expires_in * 1000),
    };
    await updateLocked(id, lock, updated);
    return updated;
  });
}

export async function accountForCookie(): Promise<
  { status: "signed-out" | "denied" | "unavailable" } | { status: "ok"; account: Account }
> {
  try {
    const id = (await cookies()).get(cookieNames().session)?.value;
    if (!validId(id)) return { status: "signed-out" };
    let session = await currentSession(id);
    if (!session) return { status: "signed-out" };
    let result = await api<Account>("/auth/me", undefined, session.access);
    if (result.status === 401) {
      session = await currentSession(id, session.access);
      if (!session) return { status: "signed-out" };
      result = await api<Account>("/auth/me", undefined, session.access);
    }
    if (result.status === 403) return { status: "denied" };
    if (result.status !== 200 || !result.data?.id) return { status: "unavailable" };
    return { status: "ok", account: result.data };
  } catch { return { status: "unavailable" }; }
}

export async function logout(id: string) {
  if (!validId(id)) return { revoked: true, hint: null };
  const session = await locked(id, async lock => {
    const s = await readSession(id);
    await updateLocked(id, lock, null);
    return s;
  });
  if (!session) return { revoked: true, hint: null };
  try {
    const result = await api<{ revoked: boolean }>("/auth/logout", { refresh_token: session.refresh });
    return { revoked: result.status === 200 && result.data?.revoked === true, hint: session.idToken };
  } catch { return { revoked: false, hint: session.idToken }; }
}
