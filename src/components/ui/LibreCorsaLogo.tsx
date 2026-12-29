import React from "react";
// Changed for SUVAT: this file drew LibreCorsa's logo. It keeps its name so nothing that uses it has to change
export type LogoTone = "on-dark" | "on-light" | "mono";
export interface LibreCorsaLogoProps { variant?: "full" | "compact" | "mark"; size?: "sm" | "md" | "lg"; className?: string; subtitle?: string; tone?: LogoTone }
export interface LibreCorsaMarkProps { className?: string; title?: string; tone?: LogoTone; detail?: "auto" | "full" | "small" }
export const LibreCorsaMark: React.FC<LibreCorsaMarkProps> = ({ className = "h-10 w-10", title = "SUVAT" }) => (
  <svg viewBox="0 0 64 64" className={className} {...(title ? { role: "img", "aria-label": title } : { "aria-hidden": true })}><rect width="64" height="64" rx="14" fill="#11131a"/><path d="M9 47C20 13 44 13 55 47" fill="none" stroke="#f3f5f7" strokeWidth="5" strokeLinecap="round" strokeDasharray=".1 8.4"/><path d="M7 53h50" stroke="#cf0" strokeWidth="5" strokeLinecap="round"/></svg>
);
const S = { sm: ["h-8 w-8", "1.55rem"], md: ["h-11 w-11", "2.1rem"], lg: ["h-[clamp(2.75rem,min(13vw,12vh),4rem)] w-[clamp(2.75rem,min(13vw,12vh),4rem)]", "clamp(2.2rem,min(11vw,10vh),3.6rem)"] } as const;
export const LibreCorsaLogo: React.FC<LibreCorsaLogoProps> = ({ variant = "full", size, className = "" }) => {
  if (variant === "mark") return <LibreCorsaMark className={className || "h-10 w-10"} />;
  const [m, f] = S[size ?? (variant === "compact" ? "sm" : "md")];
  return (
    <div translate="no" dir="ltr" data-toast-avoid="" className={`inline-flex max-w-full items-center gap-3 select-none ${className}`}>
      <LibreCorsaMark className={`${m} shrink-0`} title="" />
      <span className="suvat-word" style={{ fontSize: f }} role="img" aria-label="SUVAT">suvat</span>
    </div>
  );
};
