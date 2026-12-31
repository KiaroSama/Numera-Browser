import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Numera Browser",
  description: "Local-first browser profile manager for authorized testing and automation.",
};

const PRE_PAINT_THEME = `(() => {
  try {
    const pref = localStorage.getItem("numera.themePref") || "system";
    const sysDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
    const t = pref === "light" ? "light" : pref === "dark" ? "dark" : (sysDark ? "dark" : "light");
    document.documentElement.dataset.theme = t;
    document.documentElement.style.backgroundColor = t === "light" ? "#f9f9fa" : "#191a23";
  } catch {
    document.documentElement.dataset.theme = "dark";
  }
})();`;

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" data-theme="dark" suppressHydrationWarning>
      <head>
        <link
          rel="preload"
          href="/fonts/roboto-400.woff2"
          as="font"
          type="font/woff2"
          crossOrigin="anonymous"
        />
        <link
          rel="preload"
          href="/fonts/roboto-500.woff2"
          as="font"
          type="font/woff2"
          crossOrigin="anonymous"
        />
        <link rel="icon" href="/favicon.ico" sizes="any" />
        <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
        <script dangerouslySetInnerHTML={{ __html: PRE_PAINT_THEME }} />
      </head>
      <body>{children}</body>
    </html>
  );
}
