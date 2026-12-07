import React from "react";
import ReactDOM from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import "katex/dist/katex.min.css";
import App from "./App";

if (isTauri()) {
  const report = (message: string, stack?: string) => {
    void invoke("report_frontend_error", {
      message,
      stack: stack ?? null,
    }).catch(() => undefined);
  };
  window.addEventListener("error", (event) => {
    report(event.message || String(event.error), event.error?.stack);
  });
  window.addEventListener("unhandledrejection", (event) => {
    const reason = event.reason;
    report(
      reason instanceof Error ? reason.message : String(reason),
      reason instanceof Error ? reason.stack : undefined,
    );
  });
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
