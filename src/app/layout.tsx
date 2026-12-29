import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import "./globals.css";
import { withBasePath } from "@/lib/base-path";
import { buildIdFromEnv } from "@/lib/build-id";
import { FORWARD_TO_GAME } from "@/lib/home/forward-to-game";
import { I18nProvider } from "@/i18n/I18nProvider";
import { LauncherHeartbeat } from "@/components/launcher/LauncherHeartbeat";
import { REPO_URL, SITE_DESCRIPTION, SITE_NAME, SITE_TITLE, SITE_URL } from "@/lib/site";
import "@fontsource/stix-two-text/600-italic.css";
import "./suvat.css";

/*
 * The UI fonts ship with the app (Latin subsets, as Google Fonts serves them; SIL OFL 1.1, licences in ./fonts).
 * Their Latin Extended subsets (Turkish, Polish, Czech…) are @font-face rules in globals.css, by unicode-range.
 * next/font/google fetched them at build time, and its Turbopack loader cannot take Google's newer
 * `/l/font?kit=…&skey=…` file URLs, so a build depended on what Google happened to return that day.
 */
// Racing Line type (docs/DESIGN.md §3): Geist for UI text, Geist Mono for labels and data,
// Chakra Petch (bold italic) for display. The wordmark is drawn as outlines (LibreCorsaLogo), so no Orbitron loads.
// Variable fonts: one file serves every weight
const geist = localFont({
  src: "./fonts/geist-variable.woff2",
  weight: "100 900",
  variable: "--font-geist",
  display: "swap",
});

const geistMono = localFont({
  src: "./fonts/geist-mono-variable.woff2",
  weight: "100 900",
  variable: "--font-geist-mono",
  display: "swap",
});

const chakraPetch = localFont({
  src: [
    { path: "./fonts/chakra-petch-600-normal.woff2", weight: "600", style: "normal" },
    { path: "./fonts/chakra-petch-600-italic.woff2", weight: "600", style: "italic" },
    { path: "./fonts/chakra-petch-700-normal.woff2", weight: "700", style: "normal" },
    { path: "./fonts/chakra-petch-700-italic.woff2", weight: "700", style: "italic" },
  ],
  variable: "--font-chakra",
  display: "swap",
});

const BUILD_ID = buildIdFromEnv();

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: { default: SITE_TITLE, template: `%s | ${SITE_NAME}` },
  description: SITE_DESCRIPTION,
  applicationName: SITE_NAME,
  keywords: [
    "sim racing",
    "racing simulator",
    "browser racing game",
    "free racing game",
    "open source racing game",
    "motorsport simulator",
    "formula car",
    "GT3",
    "force feedback",
    "WebGL",
  ],
  authors: [{ name: "Zak Edwards" }, { name: "Alp Yalay (LibreCorsa)", url: "https://librecorsa.org" }],
  category: "games",
  // The patch notes as RSS (src/app/feed.xml): pages with their own alternates leave it to the home page
  alternates: { canonical: "/" },
  robots: {
    index: true,
    follow: true,
    googleBot: { index: true, follow: true, "max-image-preview": "large", "max-snippet": -1, "max-video-preview": -1 },
  },
  openGraph: {
    type: "website",
    url: "/",
    siteName: SITE_NAME,
    title: SITE_TITLE,
    description: SITE_DESCRIPTION,
    locale: "en_US",
  },
  twitter: { card: "summary_large_image", title: SITE_TITLE, description: SITE_DESCRIPTION },
  // The deployed build's commit (src/lib/build-id.ts), read from the page by the usage counter and the update check
  // rather than built into the game's script, so a deploy doesn't change the game's cached files
  ...(BUILD_ID ? { other: { "lc-build": BUILD_ID } } : {}),
  // Metadata URLs don't get a base path on their own
  // The SVG emblem draws its small version under 32 px; the PNG and ICO frames are for browsers without SVG icons
  icons: { icon: [{ url: withBasePath("/branding/mark.svg"), type: "image/svg+xml" }], apple: [{ url: withBasePath("/branding/icon-192.png") }] },
};

export const viewport: Viewport = {
  // ui-allow: hex-in-style the browser chrome's colour is metadata, which cannot read a CSS token (lc-void)
  themeColor: "#08090D",
  colorScheme: "dark",
  // Draw under the notch, Dynamic Island and home indicator: the scene runs edge to edge and the UI keeps
  // to the safe area by itself (.lc-safe-frame, env(safe-area-inset-*); docs/DESIGN.md §9)
  viewportFit: "cover",
};

// schema.org description for search results: the site (its name in results), the game and who makes them, linked by
// id. Naming this site and my accounts here is what tells search engines which LibreCorsa site is the game's own
const jsonLd = { "@context": "https://schema.org", "@type": "VideoGame", name: SITE_NAME, description: SITE_DESCRIPTION, license: "https://www.gnu.org/licenses/agpl-3.0.html", isBasedOn: REPO_URL };

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html
      lang="en"
      className={`dark ${geist.variable} ${geistMono.variable} ${chakraPetch.variable}`}
    >
      <body className="bg-lc-void text-lc-chalk antialiased">
        {/* Old links to "/" go on to the game at /play before the home page is drawn (forward-to-game.ts) */}
        <script dangerouslySetInnerHTML={{ __html: FORWARD_TO_GAME }} />
        <script
          type="application/ld+json"
          // Static data, escaped so it can't close the script element
          dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd).replace(/</g, "\\u003c") }}
        />
        <I18nProvider>{children}</I18nProvider>
        {/* Under the offline launcher, it quits once no page of the game is open */}
        <LauncherHeartbeat />
      </body>
    </html>
  );
}

