import { useMemo } from "react";
import { renderRichText } from "../lib/markdown";

export function RichText({ text, className }: { text: string; className?: string }) {
  const html = useMemo(() => renderRichText(text), [text]);
  return (
    <div
      className={className ? `rich-text ${className}` : "rich-text"}
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}
