export default function AccountLoading() {
  return (
    <div role="status" aria-live="polite" className="mx-auto w-full max-w-3xl px-6 py-12 md:py-20">
      <span className="sr-only">Loading your account</span>
      <div aria-hidden="true">
        <div className="h-9 w-48 rounded-lg bg-muted" />
        <div className="mt-6 space-y-4 rounded-2xl border bg-card p-6">
          <div className="h-5 w-2/3 rounded bg-muted" />
          <div className="h-5 w-1/2 rounded bg-muted" />
        </div>
      </div>
    </div>
  );
}
