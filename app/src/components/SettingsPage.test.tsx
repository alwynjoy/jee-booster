import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CoverageProgress } from "../lib/commands";

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

vi.mock("../lib/commands", () => ({
  getCoverageProgress: vi.fn(),
  getSettings: vi.fn(),
  importContentPack: vi.fn(),
  previewContentPack: vi.fn(),
  resetCoverage: vi.fn(),
}));

import { open } from "@tauri-apps/plugin-dialog";
import {
  getCoverageProgress,
  getSettings,
  importContentPack,
  previewContentPack,
  resetCoverage,
} from "../lib/commands";
import { SettingsPage } from "./SettingsPage";

const coverage: CoverageProgress = {
  mode: "mini",
  total: 100,
  seen: 40,
  unseen: 60,
  percent: 40,
  minCycle: 0,
  maxCycle: 4,
  chapters: [],
};

describe("SettingsPage", () => {
  const onContentChanged = vi.fn();

  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(getSettings).mockResolvedValue({
      settings: { font_scale: "120" },
    });
    vi.mocked(getCoverageProgress).mockResolvedValue(coverage);
    vi.mocked(resetCoverage).mockResolvedValue(40);
  });

  const renderPage = () =>
    render(
      <SettingsPage
        paths={{
          dataDir: "/tmp/jee-booster",
        }}
        meta={{
          questionCount: 2187,
        }}
        error={null}
        onContentChanged={onContentChanged}
      />,
    );

  it("browses for a content pack file", async () => {
    vi.mocked(open).mockResolvedValue("/tmp/physics.jeepack");

    renderPage();

    fireEvent.click(screen.getByRole("button", { name: /browse/i }));
    await waitFor(() =>
      expect(screen.getByLabelText(/content pack file/i)).toHaveValue(
        "/tmp/physics.jeepack",
      ),
    );
    expect(open).toHaveBeenCalledWith(
      expect.objectContaining({
        filters: [{ name: "Content packs", extensions: ["jeepack"] }],
      }),
    );
  });

  it("validates and imports a content pack", async () => {
    vi.mocked(previewContentPack).mockResolvedValue({
      packId: "seed-physics-0.1.0",
      version: "0.1.0",
      questions: 2187,
      newQuestions: 10,
      updatedQuestions: 5,
      unchangedQuestions: 2172,
      retiredQuestions: 0,
      duplicates: 66,
      needsReview: 0,
      testEligible: 2118,
      assets: 2966,
    });
    vi.mocked(importContentPack).mockResolvedValue({
      packId: "seed-physics-0.1.0",
      version: "0.1.0",
      newQuestions: 10,
      updatedQuestions: 5,
      unchangedQuestions: 2172,
      retiredQuestions: 0,
      assets: 2966,
    });

    renderPage();

    fireEvent.change(screen.getByLabelText(/content pack file/i), {
      target: { value: "/tmp/physics.jeepack" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Validate" }));

    expect(await screen.findByText(/2,187 question\(s\)/)).toBeInTheDocument();
    expect(screen.getByText("10 new")).toBeInTheDocument();
    expect(screen.getByText("2,966 assets")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Import" }));

    await waitFor(() =>
      expect(importContentPack).toHaveBeenCalledWith("/tmp/physics.jeepack"),
    );
    expect(
      await screen.findByText(/imported seed-physics-0\.1\.0/i),
    ).toBeInTheDocument();
    expect(onContentChanged).toHaveBeenCalledTimes(1);
  });

  it("does not render the removed custom question import", () => {
    renderPage();
    expect(screen.queryByText(/import questions/i)).not.toBeInTheDocument();
    expect(screen.queryByText(/my questions/i)).not.toBeInTheDocument();
  });

  it("shows storage paths and resets a coverage mode with confirmation", async () => {
    renderPage();

    expect(screen.getByText("/tmp/jee-booster")).toBeInTheDocument();
    expect(screen.getByText("2,187")).toBeInTheDocument();
    expect(
      screen.getByText(/Physics question bank curated by Eduniti/i),
    ).toBeInTheDocument();
    expect(await screen.findByText("font_scale")).toBeInTheDocument();

    const resetButtons = await screen.findAllByRole("button", { name: "Reset" });
    fireEvent.click(resetButtons[0]);
    const dialog = await screen.findByRole("dialog", {
      name: /reset mini mock coverage/i,
    });
    expect(resetCoverage).not.toHaveBeenCalled();
    fireEvent.click(within(dialog).getByRole("button", { name: /reset coverage/i }));

    await waitFor(() => {
      expect(resetCoverage).toHaveBeenCalledWith(
        "mini",
        expect.objectContaining({ subjectId: "phy" }),
      );
    });
    expect(
      await screen.findByText(/advanced 40 questions to the next pass \(pass 4\)/i),
    ).toBeInTheDocument();
  });
});
