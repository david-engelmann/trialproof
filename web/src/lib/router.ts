import { useCallback, useEffect, useState } from "react";

export type Route =
  | { name: "overview" }
  | { name: "leaderboard" }
  | { name: "model"; slug: string }
  | { name: "crystallization" }
  | { name: "tpl1" }
  | { name: "submit" }
  | { name: "not_found"; path: string };

export function parseRoute(pathname: string): Route {
  const clean = pathname.replace(/\/+$/, "") || "/";
  if (clean === "/") return { name: "overview" };
  if (clean === "/leaderboard") return { name: "leaderboard" };
  if (clean === "/crystallization") return { name: "crystallization" };
  if (clean === "/tpl1") return { name: "tpl1" };
  if (clean === "/submit") return { name: "submit" };
  const match = clean.match(/^\/models\/([^/]+)$/);
  if (match) {
    return { name: "model", slug: decodeURIComponent(match[1]) };
  }
  return { name: "not_found", path: clean };
}

export function useRouter(): {
  pathname: string;
  route: Route;
  navigate: (to: string) => void;
} {
  const [pathname, setPathname] = useState<string>(() =>
    typeof window !== "undefined" ? window.location.pathname : "/"
  );

  useEffect(() => {
    const onPop = () => {
      setPathname(window.location.pathname);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);

  const navigate = useCallback((to: string) => {
    if (to === window.location.pathname) return;
    window.history.pushState({}, "", to);
    setPathname(to);
    window.scrollTo({ top: 0, behavior: "auto" });
  }, []);

  return {
    pathname,
    route: parseRoute(pathname),
    navigate,
  };
}
