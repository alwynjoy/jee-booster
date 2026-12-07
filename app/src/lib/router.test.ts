import { describe, expect, it } from "vitest";
import { locationFromHash, routeFromHash } from "./router";

describe("routeFromHash", () => {
  it.each([
    ["", "home"],
    ["#/", "home"],
    ["#/build", "build"],
    ["#/build/mini", "build-mini"],
    ["#/build/chapter", "build-chapter"],
    ["#/build/custom", "build-custom"],
    ["#/build/rank", "build-rank"],
    ["#/browse", "browse"],
    ["#/practice", "practice"],
    ["#/test/attempt-1", "exam"],
    ["#/results/attempt-1", "results"],
    ["#/review/attempt-1", "review"],
    ["#/mistakes", "mistakes"],
    ["#/bookmarks", "bookmarks"],
    ["#/practice/session-1", "practice-session"],
    ["#/history", "history"],
    ["#/settings", "settings"],
  ])("maps %s to %s", (hash, expected) => {
    expect(routeFromHash(hash)).toBe(expected);
  });

  it("extracts attempt and practice session IDs", () => {
    expect(locationFromHash("#/test/attempt-1")).toEqual({
      route: "exam",
      id: "attempt-1",
    });
    expect(locationFromHash("#/results/attempt-1")).toEqual({
      route: "results",
      id: "attempt-1",
    });
    expect(locationFromHash("#/review/attempt-1")).toEqual({
      route: "review",
      id: "attempt-1",
    });
    expect(locationFromHash("#/practice/session-1")).toEqual({
      route: "practice-session",
      id: "session-1",
    });
  });

  it("falls back to home for unknown routes", () => {
    expect(routeFromHash("#/does-not-exist")).toBe("home");
  });
});
