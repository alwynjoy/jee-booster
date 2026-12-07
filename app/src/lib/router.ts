import { useEffect, useState } from "react";

export type Route =
  | "home"
  | "build"
  | "build-mini"
  | "build-chapter"
  | "build-custom"
  | "build-rank"
  | "browse"
  | "practice"
  | "practice-session"
  | "exam"
  | "results"
  | "review"
  | "history"
  | "mistakes"
  | "bookmarks"
  | "settings";

const ROUTES: Record<string, Route> = {
  "": "home",
  "#/": "home",
  "#/build": "build",
  "#/build/mini": "build-mini",
  "#/build/chapter": "build-chapter",
  "#/build/custom": "build-custom",
  "#/build/rank": "build-rank",
  "#/browse": "browse",
  "#/practice": "practice",
  "#/history": "history",
  "#/mistakes": "mistakes",
  "#/bookmarks": "bookmarks",
  "#/settings": "settings",
};

export interface HashLocation {
  route: Route;
  id: string | null;
}

export function locationFromHash(hash: string): HashLocation {
  const exam = /^#\/test\/([^/]+)$/.exec(hash);
  if (exam) return { route: "exam", id: decodeURIComponent(exam[1]) };
  const results = /^#\/results\/([^/]+)$/.exec(hash);
  if (results) return { route: "results", id: decodeURIComponent(results[1]) };
  const review = /^#\/review\/([^/]+)$/.exec(hash);
  if (review) return { route: "review", id: decodeURIComponent(review[1]) };
  const practice = /^#\/practice\/([^/]+)$/.exec(hash);
  if (practice) {
    return { route: "practice-session", id: decodeURIComponent(practice[1]) };
  }
  const route = ROUTES[hash];
  if (route) return { route, id: null };
  return { route: "home", id: null };
}

export function routeFromHash(hash: string): Route {
  return locationFromHash(hash).route;
}

export function useHashLocation(): HashLocation {
  const [location, setLocation] = useState<HashLocation>(() =>
    locationFromHash(window.location.hash),
  );

  useEffect(() => {
    const onChange = () => setLocation(locationFromHash(window.location.hash));
    window.addEventListener("hashchange", onChange);
    return () => window.removeEventListener("hashchange", onChange);
  }, []);

  return location;
}
