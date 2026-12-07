import { useState } from "react";
import { openExternalUrl } from "../lib/commands";

export function ExternalLinkButton({
  url,
  label,
  className = "btn btn-quiet btn-small",
}: {
  url: string;
  label: string;
  className?: string;
}) {
  const [error, setError] = useState<string | null>(null);

  const open = async () => {
    setError(null);
    try {
      await openExternalUrl(url);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : "Could not open the link.");
    }
  };

  return (
    <div className="external-link">
      <button type="button" className={className} onClick={() => void open()}>
        {label}
      </button>
      {error && (
        <span className="external-link-error" role="alert">
          {error}
        </span>
      )}
    </div>
  );
}
