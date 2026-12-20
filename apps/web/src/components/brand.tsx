export function Brand() {
  return (
    <div className="flex items-center gap-3" aria-label="MedProof">
      <span className="grid size-10 place-items-center rounded-xl bg-primary text-white" aria-hidden="true">
        <svg viewBox="0 0 32 32" fill="none" className="size-7">
          <path d="M9 4.5h10l5 5V27H9a2 2 0 0 1-2-2V6.5a2 2 0 0 1 2-2Z" stroke="currentColor" strokeWidth="2" strokeLinejoin="round" />
          <path d="M18.5 4.5V10H24M11 18l3.5 3.5L21 14" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      </span>
      <span className="text-xl font-semibold tracking-tight">MedProof</span>
    </div>
  );
}
