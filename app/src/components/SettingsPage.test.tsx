import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CoverageProgress } from "../lib/commands";

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

vi.mock("../lib/commands", () => ({
  getCoverageProgress: vi.fn(),
  getSettings: vi.fn(),
  importCustomQuestions: vi.fn(),
  previewCustomImport: vi.fn(),
  resetCoverage: vi.fn(),
}));

import { open } from "@tauri-apps/plugin-dialog";
import {
  getCoverageProgress,
  getSettings,
  importCustomQuestions,
  previewCustomImport,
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
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(getSettings).mockResolvedValue({
      settings: { font_scale: "120" },
    });
    vi.mocked(getCoverageProgress).mockResolvedValue(coverage);
    vi.mocked(resetCoverage).mockResolvedValue(40);
  });

  it("allows browsing for an import file", async () => {
    vi.mocked(open).mockResolvedValue("/tmp/selected-questions.json");

    render(
      <SettingsPage
        paths={{
          dataDir: "/tmp/jee-booster",
        }}
        meta={{
          questionCount: 2187,
        }}
        error={null}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /browse/i }));
    await waitFor(() =>
      expect(screen.getByLabelText(/question file/i)).toHaveValue(
        "/tmp/selected-questions.json",
      ),
    );
  });

  it("validates and imports questions with explicit mode tags", async () => {
    vi.mocked(previewCustomImport).mockResolvedValue({
      source: "/tmp/questions.json",
      rows: [
        {
          row: 1,
          id: "usr:1",
          subject: "Mathematics",
          chapter: "Algebra",
          modes: ["rank_booster"],
          errors: [],
          duplicate: false,
        },
      ],
      validCount: 1,
      errorCount: 0,
      duplicateCount: 0,
    });
    vi.mocked(importCustomQuestions).mockResolvedValue({
      imported: 1,
      skippedDuplicates: 0,
      ids: ["usr:1"],
    });

    render(
      <SettingsPage
        paths={{
          dataDir: "/tmp/jee-booster",
        }}
        meta={{
          questionCount: 2187,
        }}
        error={null}
      />,
    );

    fireEvent.change(screen.getByLabelText(/question file/i), {
      target: { value: "/tmp/questions.json" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Validate" }));
    expect(await screen.findByText("rank booster")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Import" }));

    await waitFor(() =>
      expect(importCustomQuestions).toHaveBeenCalledWith("/tmp/questions.json"),
    );
    expect(await screen.findByText(/imported 1 question/i)).toBeInTheDocument();
  });

  it("shows storage paths and resets a coverage mode with confirmation", async () => {
    render(
      <SettingsPage
        paths={{
          dataDir: "/tmp/jee-booster",
        }}
        meta={{
          questionCount: 2187,
        }}
        error={null}
      />,
    );

    expect(screen.getByText("/tmp/jee-booster")).toBeInTheDocument();
    expect(screen.getByText("2,187")).toBeInTheDocument();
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
