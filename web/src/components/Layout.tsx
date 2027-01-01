import { useState, type ReactNode } from "react";
import { BrandMark } from "./BrandMark";

export type Theme = "light" | "dark";

interface LayoutProps {
  pathname: string;
  navigate: (to: string) => void;
  theme: Theme;
  onToggleTheme: () => void;
  children: ReactNode;
}

const NAV_ITEMS = [
  { to: "/", label: "Overview" },
  { to: "/leaderboard", label: "Leaderboard" },
  { to: "/crystallization", label: "Crystallization" },
  { to: "/tpl1", label: "TPL-1 Lab" },
  { to: "/submit", label: "Validator" },
];

export function Layout({
  pathname,
  navigate,
  theme,
  onToggleTheme,
  children,
}: LayoutProps) {
  const [menuOpen, setMenuOpen] = useState(false);

  const isActive = (to: string) => {
    if (to === "/") return pathname === "/" || pathname === "";
    if (to === "/leaderboard" && pathname.startsWith("/models/")) return true;
    return pathname === to || pathname.startsWith(`${to}/`);
  };

  const handleNav = (e: React.MouseEvent<HTMLAnchorElement>, to: string) => {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) return;
    e.preventDefault();
    setMenuOpen(false);
    navigate(to);
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-inner">
          <a href="/" className="brand" onClick={(e) => handleNav(e, "/")}>
            <BrandMark size={30} />
            <span className="brand-wordmark">
              <span className="brand-name">trialproof.dev</span>
              <span className="brand-sub">Open-Weight Metallurgy Lab</span>
            </span>
          </a>

          <nav className="nav-links" aria-label="Primary">
            {NAV_ITEMS.map((item) => (
              <a
                key={item.to}
                href={item.to}
                className={`nav-link${isActive(item.to) ? " active" : ""}`}
                onClick={(e) => handleNav(e, item.to)}
              >
                {item.label}
              </a>
            ))}
          </nav>

          <div className="topbar-actions">
            <button
              type="button"
              className="icon-btn"
              onClick={onToggleTheme}
              aria-label={`Switch to ${theme === "light" ? "dark" : "light"} theme`}
              title={`Switch to ${theme === "light" ? "dark" : "light"} theme`}
            >
              <span aria-hidden="true">{theme === "light" ? "☾" : "☀"}</span>
              <span>{theme === "light" ? "Obsidian" : "Lab"}</span>
            </button>

            <a
              href="https://github.com/david-engelmann/trialproof"
              target="_blank"
              rel="noreferrer"
              className="icon-btn desktop-only-action"
            >
              GitHub
            </a>

            <button
              type="button"
              className="icon-btn menu-btn"
              onClick={() => setMenuOpen((o) => !o)}
              aria-expanded={menuOpen}
              aria-label="Toggle navigation menu"
            >
              {menuOpen ? "Close" : "Menu"}
            </button>
          </div>
        </div>

        <nav
          className={`mobile-drawer${menuOpen ? " open" : ""}`}
          aria-label="Mobile"
        >
          {NAV_ITEMS.map((item) => (
            <a
              key={item.to}
              href={item.to}
              className={`nav-link${isActive(item.to) ? " active" : ""}`}
              onClick={(e) => handleNav(e, item.to)}
            >
              {item.label}
            </a>
          ))}
          <a
            href="https://github.com/david-engelmann/trialproof"
            target="_blank"
            rel="noreferrer"
            className="nav-link"
          >
            GitHub ↗
          </a>
        </nav>
      </header>

      <main className="main-container">{children}</main>

      <footer className="footer">
        <div className="footer-inner">
          <div>
            <strong style={{ color: "var(--ink)" }}>trialproof.dev</strong> ·
            Paired Base → Post-RL metallurgy benchmark (
            <code>trialproof-run-v1</code>, zero external CDNs)
          </div>
          <div className="footer-links">
            <a
              href="https://hardground.durer.online"
              target="_blank"
              rel="noreferrer"
            >
              hardground.durer.online
            </a>
            <a href="https://durer.online" target="_blank" rel="noreferrer">
              durer.online
            </a>
            <a
              href="https://schlieren.durer.online"
              target="_blank"
              rel="noreferrer"
            >
              schlieren.durer.online
            </a>
            <a
              href="https://drypoint.durer.online"
              target="_blank"
              rel="noreferrer"
            >
              drypoint.durer.online
            </a>
            <a
              href="https://github.com/david-engelmann/trialproof"
              target="_blank"
              rel="noreferrer"
            >
              Source (MIT)
            </a>
          </div>
        </div>
      </footer>
    </div>
  );
}
