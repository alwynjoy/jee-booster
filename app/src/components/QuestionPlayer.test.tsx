import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { ExamQuestion } from "../lib/commands";

vi.mock("../lib/commands", () => ({
  assetUrl: vi.fn((path: string) => `asset://localhost/${path}`),
}));

import { QuestionPlayer } from "./QuestionPlayer";

const base: ExamQuestion = {
  id: "q1",
  position: 1,
  section: "A",
  qType: "msq",
  stemMd: "Choose all correct statements with $x^2$.",
  options: [
    { label: "A", textMd: "First" },
    { label: "B", textMd: "Second" },
    { label: "C", textMd: "Third" },
    { label: "D", textMd: "Fourth" },
  ],
  figures: [],
  sourceImage: null,
  subjectId: "phy",
  subjectName: "Physics",
  chapterId: null,
  chapterName: null,
  sourceTitle: null,
  year: null,
  qno: null,
  ocrStatus: "ok",
  response: null,
  marked: false,
  visited: false,
};

describe("QuestionPlayer", () => {
  it("toggles MSQ options as an exact label set", () => {
    const onResponse = vi.fn();
    render(
      <QuestionPlayer
        question={base}
        response={["A"]}
        onResponse={onResponse}
        onClear={() => undefined}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /third/i }));
    expect(onResponse).toHaveBeenCalledWith(["A", "C"]);
  });

  it("accepts only valid numerical keypad input", () => {
    const onResponse = vi.fn();
    render(
      <QuestionPlayer
        question={{ ...base, qType: "numerical", options: [] }}
        response={null}
        onResponse={onResponse}
        onClear={() => undefined}
      />,
    );

    const input = screen.getByLabelText("Numerical answer");
    fireEvent.change(input, { target: { value: "1.2.3" } });
    expect(onResponse).not.toHaveBeenCalled();

    fireEvent.change(input, { target: { value: "12" } });
    expect(onResponse).toHaveBeenLastCalledWith("12");

    fireEvent.click(screen.getByRole("button", { name: "4" }));
    expect(onResponse).toHaveBeenLastCalledWith("4");
  });

  it("renders maths and exposes figure zoom", () => {
    const { container } = render(
      <QuestionPlayer
        question={{
          ...base,
          qType: "mcq",
          figures: ["/tmp/figure.webp"],
        }}
        response={null}
        onResponse={() => undefined}
        onClear={() => undefined}
      />,
    );

    expect(container.querySelector(".katex")).not.toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /click to zoom/i }));
    expect(screen.getByAltText("Zoomed question figure")).toBeInTheDocument();
  });
});
