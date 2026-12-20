import { NextRequest, NextResponse } from "next/server";
import { config, cookieNames, cookieOptions, logout } from "@/lib/session";

export const dynamic = "force-dynamic";

export async function POST(request: NextRequest) {
  let c: ReturnType<typeof config>;
  try { c = config(); } catch { return new Response("Authentication unavailable", { status: 503 }); }
  if (request.headers.get("origin") !== c.origin) return new Response("Forbidden", { status: 403 });
  const id = request.cookies.get(cookieNames().session)?.value;
  try {
    const result = id ? await logout(id) : { revoked: true, hint: null };
    let target = new URL(result.revoked ? "/" : "/?error=logout", c.origin);
    if (result.hint) {
      target = new URL(c.issuer + "/protocol/openid-connect/logout");
      target.search = new URLSearchParams({
        id_token_hint: result.hint, client_id: c.clientId, post_logout_redirect_uri: c.origin + "/",
      }).toString();
    }
    const response = NextResponse.redirect(target, 303);
    response.cookies.set(cookieNames().session, "", cookieOptions(0));
    response.cookies.set(cookieNames().logoutWarning, result.revoked ? "" : "1", cookieOptions(result.revoked ? 0 : 120));
    response.headers.set("Cache-Control", "no-store");
    response.headers.set("Referrer-Policy", "no-referrer");
    return response;
  } catch {
    return new Response("Session service unavailable. Please retry sign out.", { status: 503 });
  }
}
