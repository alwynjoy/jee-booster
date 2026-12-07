import { useEffect, useState } from "react";
import {
  CommandError,
  getAppPaths,
  getMeta,
  listSubjects,
  type AppPaths,
  type Meta,
  type SubjectOverview,
} from "./lib/commands";
import { type Route, useHashLocation } from "./lib/router";
import { subjectCards } from "./lib/subjects";
import { BuildChooser } from "./components/BuildChooser";
import { BuilderPage } from "./components/BuilderPage";
import { BrowsePage } from "./components/BrowsePage";
import { CoverageOverview } from "./components/CoverageOverview";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { ExamPage } from "./components/ExamPage";
import { HistoryPage } from "./components/HistoryPage";
import { PracticePage } from "./components/PracticePage";
import { PracticeSessionPage } from "./components/PracticeSessionPage";
import { ResultsPage } from "./components/ResultsPage";
import { ReviewPage } from "./components/ReviewPage";
import { SettingsPage } from "./components/SettingsPage";
import "./styles/tokens.css";
import "./App.css";

const NAV_ITEMS: Array<{ route: Route; label: string; href: string }> = [
  { route: "home", label: "Home", href: "#/" },
  { route: "build", label: "Create Test", href: "#/build" },
  { route: "browse", label: "Browse", href: "#/browse" },
  { route: "practice", label: "Practice", href: "#/practice" },
  { route: "history", label: "History", href: "#/history" },
  { route: "settings", label: "Settings", href: "#/settings" },
];

function navActive(item: Route, route: Route): boolean {
  if (item === "build") return route.startsWith("build");
  if (item === "practice") {
    return route === "practice" || route === "practice-session";
  }
  if (item === "history") {
    return ["history", "mistakes", "bookmarks", "results", "review"].includes(route);
  }
  return item === route;
}

function App() {
  const { route, id } = useHashLocation();
  const [meta, setMeta] = useState<Meta | null>(null);
  const [paths, setPaths] = useState<AppPaths | null>(null);
  const [subjects, setSubjects] = useState<SubjectOverview[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [contentVersion, setContentVersion] = useState(0);

  useEffect(() => {
    let mounted = true;

    Promise.all([getMeta(), getAppPaths(), listSubjects()])
      .then(([nextMeta, nextPaths, nextSubjects]) => {
        if (!mounted) return;
        setMeta(nextMeta);
        setPaths(nextPaths);
        setSubjects(nextSubjects);
      })
      .catch((err: unknown) => {
        if (!mounted) return;
        setError(
          err instanceof CommandError
            ? err.message
            : "Could not connect to the JEE Booster core.",
        );
      })
      .finally(() => {
        if (mounted) setLoading(false);
      });

    return () => {
      mounted = false;
    };
  }, [contentVersion]);

  const refreshContent = () => {
    setLoading(true);
    setError(null);
    setContentVersion((value) => value + 1);
  };

  return (
    <div className={route === "exam" ? "app-shell exam-mode" : "app-shell"}>
      <header className="topbar">
        <a className="brand" href="#/" aria-label="JEE Booster home">
          <span className="brand-mark">JEE</span>
          <span className="brand-copy">
            <strong>PYQ</strong>
            <small>Physics CBT</small>
          </span>
        </a>

        <nav className="main-nav" aria-label="Main navigation">
          {NAV_ITEMS.map((item) => (
            <a
              key={item.route}
              href={item.href}
              className={navActive(item.route, route) ? "nav-link active" : "nav-link"}
              aria-current={navActive(item.route, route) ? "page" : undefined}
            >
              {item.label}
            </a>
          ))}
        </nav>

        <div className="topbar-status">
          <span className={error ? "status-dot error" : "status-dot"} />
          {loading ? "Loading…" : error ? "Unavailable" : "Ready"}
        </div>
      </header>

      <main className="page">
        <ErrorBoundary key={`${route}:${id ?? ""}`}>
          {route === "home" && (
            <HomeScreen subjects={subjects} error={error} loading={loading} />
          )}
          {route === "build" && <BuildChooser />}
          {route === "build-mini" && <BuilderPage mode="mini" />}
          {route === "build-chapter" && <BuilderPage mode="chapter" />}
          {route === "build-custom" && <BuilderPage mode="custom" />}
          {route === "build-rank" && <BuilderPage mode="rank_booster" />}
          {route === "browse" && <BrowsePage />}
          {route === "practice" && <PracticePage />}
          {route === "practice-session" &&
            (id ? <PracticeSessionPage sessionId={id} /> : <PracticePage />)}
          {route === "exam" &&
            (id ? (
              <ExamPage attemptId={id} />
            ) : (
              <PlaceholderScreen
                eyebrow="Exam"
                title="Attempt not found"
                body="Open a test from the builder or history."
              />
            ))}
          {route === "results" &&
            (id ? (
              <ResultsPage attemptId={id} />
            ) : (
              <PlaceholderScreen
                eyebrow="Results"
                title="Result not found"
                body="Open a submitted attempt from history."
              />
            ))}
          {route === "review" &&
            (id ? (
              <ReviewPage attemptId={id} />
            ) : (
              <PlaceholderScreen
                eyebrow="Review"
                title="Review not found"
                body="Open a submitted attempt from history."
              />
            ))}
          {route === "history" && <HistoryPage tab="attempts" paths={paths} />}
          {route === "mistakes" && <HistoryPage tab="mistakes" paths={paths} />}
          {route === "bookmarks" && <HistoryPage tab="bookmarks" paths={paths} />}
          {route === "settings" && (
            <SettingsPage
              paths={paths}
              meta={meta}
              error={error}
              onContentChanged={refreshContent}
            />
          )}
        </ErrorBoundary>
      </main>

      <footer className="app-footer">
        <span>JEE Booster</span>
        <span>Offline · Local data only</span>
      </footer>
    </div>
  );
}

function HomeScreen(props: {
  subjects: SubjectOverview[];
  error: string | null;
  loading: boolean;
}) {
  const { subjects, error, loading } = props;
  const cards = subjectCards(subjects);

  return (
    <div className="home-grid">
      <section className="hero panel">
        <p className="eyebrow">JEE Physics · Previous Year Questions</p>
        <h1>
          Practice with purpose.
          <br />
          <span>Test like the real exam.</span>
        </h1>
        <p className="hero-copy">
          An offline, chapter-aware CBT workspace for JEE Physics. Built around real
          PYQs, weighted coverage and a no-repeat question cycle.
        </p>

        <div className="hero-actions">
          <a className="btn btn-primary" href="#/build">
            Create a test
          </a>
          <a className="btn btn-secondary" href="#/browse">
            Browse questions
          </a>
        </div>

        <div className="foundation-strip">
          <span className="pill">Study workspace</span>
          <span>Results & review</span>
          <span>Mistakes & bookmarks</span>
          <span>Offline</span>
        </div>
      </section>

      <aside className="panel status-panel">
        <div className="panel-heading">
          <div>
            <p className="eyebrow">Library</p>
            <h2>Subjects</h2>
          </div>
          <span className={error ? "status-chip error" : "status-chip"}>
            {error ? "Error" : loading ? "Checking" : "Ready"}
          </span>
        </div>

        {error ? (
          <div className="alert" role="alert">
            <strong>Could not load local data.</strong>
            <p>{error}</p>
          </div>
        ) : (
          <div className="subject-grid">
            {cards.map((subject) => (
              <div
                key={subject.code}
                className={
                  subject.installed ? "subject-card installed" : "subject-card"
                }
              >
                <div className="subject-card-head">
                  <strong>{subject.name}</strong>
                  <span
                    className={
                      subject.installed ? "soft-badge installed" : "soft-badge"
                    }
                  >
                    {subject.installed ? "Installed" : "Not installed"}
                  </span>
                </div>
                <div className="subject-counts">
                  <span>
                    <strong>{subject.questionCount.toLocaleString()}</strong> questions
                  </span>
                  <span>
                    <strong>{subject.chapterCount.toLocaleString()}</strong> chapters
                  </span>
                </div>
              </div>
            ))}
          </div>
        )}
      </aside>

      <section className="mode-grid build-mode-grid">
        <ModeCard
          number="01"
          href="#/build/mini"
          title="Mini Mock"
          body="A short full-syllabus test with JEE chapter weightage, configurable time and coverage-aware selection."
        />
        <ModeCard
          number="02"
          href="#/build/chapter"
          title="Chapter-wise"
          body="Select one or more chapters, control the MCQ/numerical mix and practise with fresh questions."
        />
        <ModeCard
          number="03"
          href="#/build/custom"
          title="Custom"
          body="Full control over chapters, years, collections, allocation, timing and marking."
        />
        <ModeCard
          number="04"
          href="#/build/rank"
          title="Rank Booster"
          body="A separate 260-question mode with its own 16 chapters, written solutions and separate progress."
        />
      </section>

      <CoverageOverview />
    </div>
  );
}

function ModeCard(props: {
  number: string;
  title: string;
  body: string;
  href: string;
}) {
  return (
    <a className="mode-card panel" href={props.href}>
      <span className="mode-number">{props.number}</span>
      <h2>{props.title}</h2>
      <p>{props.body}</p>
      <span className="mode-link">Open builder →</span>
    </a>
  );
}

function PlaceholderScreen(props: { eyebrow: string; title: string; body: string }) {
  return (
    <section className="panel placeholder-panel">
      <p className="eyebrow">{props.eyebrow}</p>
      <h1>{props.title}</h1>
      <p className="muted">{props.body}</p>
      <a className="btn btn-secondary" href="#/">
        Back to home
      </a>
    </section>
  );
}

export default App;
