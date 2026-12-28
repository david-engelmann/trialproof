import { useEffect, useState } from "react";
import { Layout, type Theme } from "./components/Layout";
import { useRouter } from "./lib/router";
import { CrystallizationPage } from "./pages/CrystallizationPage";
import { LeaderboardPage } from "./pages/LeaderboardPage";
import { ModelProfilePage } from "./pages/ModelProfilePage";
import { OverviewPage } from "./pages/OverviewPage";
import { SubmitValidatorPage } from "./pages/SubmitValidatorPage";
import { Tpl1PlaygroundPage } from "./pages/Tpl1PlaygroundPage";

const THEME_STORAGE_KEY = "trialproof-theme";

function getInitialTheme(): Theme {
  if (typeof window === "undefined") return "light";
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // ignore storage access errors
  }
  return "light";
}

export function App() {
  const { pathname, route, navigate } = useRouter();
  const [theme, setTheme] = useState<Theme>(getInitialTheme);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      meta.setAttribute("content", theme === "dark" ? "#0b0f17" : "#f4f6f9");
    }
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // ignore storage access errors
    }
  }, [theme]);

  const toggleTheme = () => setTheme((t) => (t === "light" ? "dark" : "light"));

  let view;
  switch (route.name) {
    case "overview":
      view = <OverviewPage navigate={navigate} />;
      break;
    case "leaderboard":
      view = <LeaderboardPage navigate={navigate} />;
      break;
    case "model":
      view = <ModelProfilePage slug={route.slug} navigate={navigate} />;
      break;
    case "crystallization":
      view = <CrystallizationPage navigate={navigate} />;
      break;
    case "tpl1":
      view = <Tpl1PlaygroundPage />;
      break;
    case "submit":
      view = <SubmitValidatorPage />;
      break;
    case "not_found":
      view = (
        <div className="panel" style={{ padding: 28 }}>
          <h1 className="page-title" style={{ fontSize: 28 }}>
            404 — Route not found
          </h1>
          <p className="page-lead" style={{ marginTop: 8 }}>
            No laboratory view exists at <code>{route.path}</code>.
          </p>
          <div className="hero-actions" style={{ marginTop: 16 }}>
            <a
              href="/"
              className="btn btn-primary"
              onClick={(e) => {
                e.preventDefault();
                navigate("/");
              }}
            >
              Return to Overview
            </a>
          </div>
        </div>
      );
      break;
  }

  return (
    <Layout
      pathname={pathname}
      navigate={navigate}
      theme={theme}
      onToggleTheme={toggleTheme}
    >
      {view}
    </Layout>
  );
}
