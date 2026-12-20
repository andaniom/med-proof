import { NextResponse } from "next/server";
import { challenge, config, cookieNames, cookieOptions, randomValue, redis } from "@/lib/session";

export const dynamic = "force-dynamic";

export async function GET() {
  try {
    const c = config(), state = randomValue(), verifier = randomValue(), nonce = randomValue();
    await (await redis()).set("mp:flow:" + state, JSON.stringify({ verifier, nonce }),
      { expiration: { type: "EX", value: 300 } });
    const url = new URL(c.issuer + "/protocol/openid-connect/auth");
    url.search = new URLSearchParams({
      client_id: c.clientId, redirect_uri: c.origin + "/auth/callback", response_type: "code",
      scope: "openid", state, nonce, code_challenge: challenge(verifier), code_challenge_method: "S256",
    }).toString();
    const response = NextResponse.redirect(url);
    response.cookies.set(cookieNames().state, state, cookieOptions(300));
    response.headers.set("Cache-Control", "no-store");
    return response;
  } catch {
    try { return NextResponse.redirect(new URL("/?error=service", config().origin)); }
    catch { return new Response("Authentication unavailable", { status: 503 }); }
  }
}
