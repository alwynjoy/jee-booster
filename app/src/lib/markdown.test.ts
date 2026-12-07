import { describe, expect, it } from "vitest";
import { renderRichText } from "./markdown";

describe("renderRichText", () => {
  it("renders inline and display maths through KaTeX", () => {
    const html = renderRichText("Force $F=ma$ and $$E=mc^2$$ and \\\\(a^2+b^2\\\\)");
    expect(html).toContain("katex");
    expect(html).not.toContain("$F=ma$");
    expect(html).not.toContain("\\\\(a^2+b^2\\\\)");
    expect(html).toContain("katex-display");
  });

  it("renders real OCR-style fractions and Greek symbols", () => {
    const html = renderRichText(
      "The force is $F=\\alpha\\beta p\\exp\\left(-\\frac{x^2}{\\alpha kT}\\right)$.",
    );
    expect(html).toContain("katex");
    expect(html).toContain("alpha");
    expect(html).not.toContain("$F=");
  });

  it("renders mhchem chemistry equations", () => {
    const html = renderRichText(
      "$\\ce{2H2 + O2 -> 2H2O}$ and $\\ce{Fe^3+ + e- -> Fe^2+}$",
    );
    expect(html).toContain("katex");
    expect(html).not.toContain("$\\ce{");
  });

  it("renders markdown and strips unsafe HTML", () => {
    const html = renderRichText(
      "**bold**\n\n<script>alert(1)</script>\n\n| A | B |\n|---|---|\n| 1 | 2 |",
    );
    expect(html).toContain("<strong>bold</strong>");
    expect(html).toContain("<table>");
    expect(html).not.toContain("<script");
  });

  it("keeps invalid maths renderable instead of throwing", () => {
    expect(() => renderRichText("$\\frac{1}{$")).not.toThrow();
  });
});
