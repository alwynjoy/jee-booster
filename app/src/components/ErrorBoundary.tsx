import { Component, type ErrorInfo, type ReactNode } from "react";
import { reportFrontendError } from "../lib/commands";

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  error: Error | null;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("JEE Booster screen error", error, info);
    void reportFrontendError(
      error.message,
      `${error.stack ?? ""}\n${info.componentStack ?? ""}`,
    ).catch(() => undefined);
  }

  render() {
    if (!this.state.error) return this.props.children;
    return (
      <section className="panel placeholder-panel error-boundary" role="alert">
        <p className="eyebrow">Something went wrong</p>
        <h1>This screen could not be shown</h1>
        <p className="muted">
          The rest of your local data is safe. Go back home or reopen this screen.
        </p>
        <pre>{this.state.error.message}</pre>
        <div className="hero-actions">
          <a className="btn btn-primary" href="#/">
            Back to home
          </a>
          <button
            type="button"
            className="btn btn-secondary"
            onClick={() => this.setState({ error: null })}
          >
            Try again
          </button>
        </div>
      </section>
    );
  }
}
