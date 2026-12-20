import type { Metadata } from "next";
import { GeistSans } from "geist/font/sans";
import { Brand } from "@/components/brand";
import "./globals.css";

export const metadata: Metadata = {
  title: "MedProof",
  description: "MedProof document trust workspace",
  robots: { index: false, follow: false },
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en" className={GeistSans.variable}>
      <body>
        <div className="min-h-dvh flex flex-col">
          <header className="border-b bg-white">
            <div className="mx-auto flex max-w-7xl items-center justify-between px-6 py-4 md:px-10">
              <Brand />
              <span className="text-sm font-medium text-muted-foreground">Institution access</span>
            </div>
          </header>
          <main className="flex flex-1">{children}</main>
          <footer className="border-t">
            <div className="mx-auto max-w-7xl px-6 py-5 text-sm text-muted-foreground md:px-10">
              MedProof document trust platform
            </div>
          </footer>
        </div>
      </body>
    </html>
  );
}
