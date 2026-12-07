import DOMPurify from "dompurify";
import katex from "katex";
import "katex/contrib/mhchem";
import { marked } from "marked";

interface MathToken {
  tex: string;
  display: boolean;
}

const MATH_PATTERN =
  /\$\$([\s\S]+?)\$\$|\\\[([\s\S]+?)\\\]|\$([^$\n]+?)\$|\\\(([\s\S]+?)\\\)/g;

function extractMath(source: string): { text: string; tokens: MathToken[] } {
  const tokens: MathToken[] = [];
  const text = source.replace(
    MATH_PATTERN,
    (_match, block: string, bracket: string, inline: string, paren: string) => {
      const tex = block ?? bracket ?? inline ?? paren ?? "";
      const display = block !== undefined || bracket !== undefined;
      tokens.push({ tex: tex.trim(), display });
      return `@@JEEBOOSTER_MATH_${tokens.length - 1}@@`;
    },
  );
  return { text, tokens };
}

export function renderRichText(source: string): string {
  const { text, tokens } = extractMath(source);
  const parsed = marked.parse(text, {
    async: false,
    gfm: true,
    breaks: true,
  }) as string;
  let html = parsed;
  tokens.forEach((token, index) => {
    const rendered = katex.renderToString(token.tex, {
      displayMode: token.display,
      throwOnError: false,
      strict: false,
      trust: false,
      output: "htmlAndMathml",
    });
    html = html.split(`@@JEEBOOSTER_MATH_${index}@@`).join(rendered);
  });
  return DOMPurify.sanitize(html, {
    USE_PROFILES: { html: true, mathMl: true, svg: true },
    ADD_ATTR: ["xmlns"],
  });
}
