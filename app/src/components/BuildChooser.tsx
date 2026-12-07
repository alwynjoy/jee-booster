const MODES = [
  {
    number: "01",
    title: "Mini Mock",
    href: "#/build/mini",
    body: "A short full-syllabus paper with JEE chapter weights and an 80/20 MCQ–numerical mix.",
    meta: "10 questions · 25 min default",
  },
  {
    number: "02",
    title: "Chapter-wise",
    href: "#/build/chapter",
    body: "Choose chapters and build a focused paper with live per-chapter allocation.",
    meta: "Chapter scope · exam-style",
  },
  {
    number: "03",
    title: "Custom",
    href: "#/build/custom",
    body: "Collections, years, manual chapter counts, custom marking and explicit scope controls.",
    meta: "Full control",
  },
  {
    number: "04",
    title: "Rank Booster",
    href: "#/build/rank",
    body: "The separate 260-question mode with its own 16 chapters and progress.",
    meta: "Independent cycle",
  },
];

export function BuildChooser() {
  return (
    <section className="build-chooser">
      <header className="builder-header">
        <div>
          <p className="eyebrow">Create Test</p>
          <h1>Choose a mode</h1>
          <p className="builder-description">
            Four entry points, one coverage engine. Every builder previews the exact
            chapter and type distribution before a question is reserved.
          </p>
        </div>
      </header>

      <div className="mode-grid build-mode-grid">
        {MODES.map((mode) => (
          <a key={mode.title} className="mode-card panel" href={mode.href}>
            <span className="mode-number">{mode.number}</span>
            <h2>{mode.title}</h2>
            <p>{mode.body}</p>
            <span className="mode-meta">{mode.meta}</span>
            <span className="mode-link">Open builder →</span>
          </a>
        ))}
      </div>
    </section>
  );
}
