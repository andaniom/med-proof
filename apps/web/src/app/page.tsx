import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { cookies } from "next/headers";
import { cookieNames } from "@/lib/session";

const messages: Record<string, string> = {
  service: "The sign-in service is unavailable. Please try again.",
  session: "Your sign-in request expired. Please start again.",
  denied: "This account cannot access MedProof. Contact your institution administrator.",
  logout: "Your local session ended, but provider sign-out could not be confirmed.",
};

function DocumentIllustration() {
  return (
    <svg viewBox="0 0 480 190" className="w-full max-w-lg" aria-hidden="true">
      <rect x="0" y="0" width="480" height="190" rx="18" fill="#e6f3f1" />
      <path d="M30 150H450M30 112H450M30 74H450M30 36H450" stroke="#c9e3df" strokeWidth="1" />
      <path d="M93 160L210 30M170 170L287 40M247 170L364 40M324 170L441 40" stroke="#c9e3df" strokeWidth="1" />
      <rect x="129" y="37" width="143" height="121" rx="9" fill="#c0dcd7" stroke="#8dbeb6" />
      <path d="M185 25h93l26 26v99a9 9 0 0 1-9 9H185a9 9 0 0 1-9-9V34a9 9 0 0 1 9-9Z" fill="#fff" stroke="#0f766e" strokeWidth="2" />
      <path d="M278 25v26h26M194 70h73M194 82h55M194 94h62" fill="none" stroke="#83aaa4" strokeWidth="3" strokeLinecap="round" />
      <circle cx="286" cy="129" r="21" fill="#0f766e" />
      <path d="m276 129 7 7 13-15" fill="none" stroke="#fff" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

export default async function Home({ searchParams }: { searchParams: Promise<{ error?: string | string[] }> }) {
  const { error } = await searchParams;
  let logoutWarning = false;
  try { logoutWarning = (await cookies()).get(cookieNames().logoutWarning)?.value === "1"; } catch {}
  const message = (typeof error === "string" && Object.hasOwn(messages, error) ? messages[error] : undefined)
    || (logoutWarning ? messages.logout : undefined);
  return (
    <div className="mx-auto grid w-full max-w-7xl content-center items-center gap-10 px-6 py-12 md:grid-cols-[1.15fr_0.85fr] md:gap-16 md:px-10 md:py-20">
      <section className="max-w-xl">
        <h1 className="max-w-[13ch] text-[clamp(2.5rem,5vw,4.5rem)] font-semibold leading-[1.06] tracking-[-0.04em]">
          Trust for clinical documents
        </h1>
        <p className="mt-5 max-w-[48ch] text-lg text-muted-foreground">
          Access your MedProof account through your institution’s identity provider.
        </p>
        <div className="mt-8 hidden md:block"><DocumentIllustration /></div>
      </section>
      <section aria-labelledby="signin-title" className="rounded-2xl border bg-card p-6 md:p-9">
        <h2 id="signin-title" className="text-2xl font-semibold tracking-tight">Sign in to MedProof</h2>
        <p className="mt-2 text-muted-foreground">Continue to your institution’s sign-in page to verify your identity.</p>
        {message && <Alert variant="destructive" className="mt-5">
          <AlertTitle>Sign-in status</AlertTitle>
          <AlertDescription>{message}</AlertDescription>
        </Alert>}
        <Button asChild size="lg" className="mt-6 min-h-11 w-full">
          <a href="/auth/login">Continue to sign in</a>
        </Button>
      </section>
    </div>
  );
}
