import { redirect } from "next/navigation";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { accountForCookie } from "@/lib/session";

export const dynamic = "force-dynamic";

export default async function AccountPage() {
  const result = await accountForCookie();
  if (result.status === "signed-out") redirect("/?error=session");
  return (
    <div className="mx-auto w-full max-w-3xl px-6 py-12 md:py-20">
      <h1 className="text-3xl font-semibold tracking-tight">Your account</h1>
      {result.status === "ok" ? (
        <section className="mt-6 rounded-2xl border bg-card p-6" aria-label="Account details">
          <dl className="space-y-4">
            <div><dt className="text-sm text-muted-foreground">Account ID</dt>
              <dd className="break-all font-mono">{result.account.id}</dd></div>
            <div><dt className="text-sm text-muted-foreground">Email</dt>
              <dd className="break-words">{result.account.email ?? "No email on file"}</dd></div>
          </dl>
        </section>
      ) : (
        <Alert variant="destructive" className="mt-6">
          <AlertTitle>{result.status === "denied" ? "Access denied" : "Account unavailable"}</AlertTitle>
          <AlertDescription>
            {result.status === "denied"
              ? "Contact your institution administrator for access."
              : "The account service could not be reached. Please retry."}
          </AlertDescription>
        </Alert>
      )}
      <div className="mt-6 flex flex-wrap gap-3">
        {result.status === "unavailable" && <Button asChild variant="outline" className="min-h-11">
          <a href="/account">Retry</a>
        </Button>}
        <form action="/auth/logout" method="post">
          <Button type="submit" variant="outline" className="min-h-11">Sign out</Button>
        </form>
      </div>
    </div>
  );
}
