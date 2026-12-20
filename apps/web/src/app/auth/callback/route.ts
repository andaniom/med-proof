import { NextRequest, NextResponse } from "next/server";
import {
  config, cookieNames, cookieOptions, equal, InvalidSession, login, redis, validId,
} from "@/lib/session";

export const dynamic = "force-dynamic";

export async function GET(request: NextRequest) {
  let c: ReturnType<typeof config>;
  try { c = config(); } catch { return new Response("Authentication unavailable", { status: 503 }); }
  const fail = (reason: string) => {
    const response = NextResponse.redirect(new URL("/?error=" + reason, c.origin));
    response.cookies.set(cookieNames().state, "", cookieOptions(0));
    response.headers.set("Cache-Control", "no-store");
    response.headers.set("Referrer-Policy", "no-referrer");
    return response;
  };
  const params = request.nextUrl.searchParams;
  const state = params.get("state"), cookie = request.cookies.get(cookieNames().state)?.value;
  if (!validId(state ?? undefined) || !validId(cookie) || !equal(state!, cookie)
    || params.getAll("state").length !== 1 || params.getAll("code").length !== 1
    || (params.has("iss") && params.get("iss") !== c.issuer) || params.has("error")) return fail("session");
  const code = params.get("code");
  if (!code || code.length > 8192) return fail("session");
  try {
    const raw = await (await redis()).getDel("mp:flow:" + state);
    if (!raw) return fail("session");
    const flow = JSON.parse(raw) as { verifier: string; nonce: string };
    if (!validId(flow.verifier) || !validId(flow.nonce)) return fail("session");
    const session = await login(code, flow.verifier, flow.nonce);
    const response = NextResponse.redirect(new URL("/account", c.origin));
    response.cookies.set(cookieNames().state, "", cookieOptions(0));
    response.cookies.set(cookieNames().session, session.id, cookieOptions(session.seconds));
    response.headers.set("Cache-Control", "no-store");
    response.headers.set("Referrer-Policy", "no-referrer");
    return response;
  } catch (error) { return fail(error instanceof InvalidSession ? "denied" : "service"); }
}
