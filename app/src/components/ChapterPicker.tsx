import { useEffect, useMemo, useRef, useState } from "react";
import type { ChapterEntry } from "../lib/commands";
import { chapterGroup, groupChapters } from "../lib/builders";

interface ChapterPickerProps {
  chapters: ChapterEntry[];
  selected: string[];
  onChange: (chapters: string[]) => void;
  title?: string;
  description?: string;
}

export function ChapterPicker({
  chapters,
  selected,
  onChange,
  title = "Chapter scope",
  description = "Choose the chapters included in this test.",
}: ChapterPickerProps) {
  const [search, setSearch] = useState("");
  const selectedSet = useMemo(() => new Set(selected), [selected]);
  const filtered = useMemo(() => {
    const query = search.trim().toLowerCase();
    if (!query) return chapters;
    return chapters.filter(
      (chapter) =>
        chapter.name.toLowerCase().includes(query) ||
        chapter.slug.toLowerCase().includes(query),
    );
  }, [chapters, search]);
  const groups = useMemo(() => groupChapters(filtered), [filtered]);

  const toggle = (chapterId: string) => {
    if (selectedSet.has(chapterId)) {
      onChange(selected.filter((id) => id !== chapterId));
    } else {
      onChange([...selected, chapterId]);
    }
  };

  const toggleGroup = (ids: string[], checked: boolean) => {
    const next = new Set(selected);
    for (const id of ids) {
      if (checked) next.add(id);
      else next.delete(id);
    }
    onChange(
      chapters.filter((chapter) => next.has(chapter.id)).map((chapter) => chapter.id),
    );
  };

  return (
    <section className="field-group" aria-labelledby="chapter-picker-title">
      <div className="field-heading">
        <div>
          <h3 id="chapter-picker-title">{title}</h3>
          <p className="muted">{description}</p>
        </div>
        <div className="inline-actions">
          <button
            type="button"
            className="btn btn-quiet btn-small"
            onClick={() => onChange(chapters.map((chapter) => chapter.id))}
          >
            Select all
          </button>
          <button
            type="button"
            className="btn btn-quiet btn-small"
            onClick={() => onChange([])}
          >
            Clear
          </button>
        </div>
      </div>

      <label className="search-field">
        <span className="sr-only">Search chapters</span>
        <input
          type="search"
          placeholder="Search chapters…"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
        />
      </label>

      <div className="chapter-groups">
        {groups.map((group) => (
          <div key={group.label} className="chapter-group">
            <GroupToggle
              label={group.label}
              ids={chapters
                .filter((chapter) => chapterGroup(chapter.id) === group.label)
                .map((chapter) => chapter.id)}
              selected={selectedSet}
              chapters={chapters.filter(
                (chapter) => chapterGroup(chapter.id) === group.label,
              )}
              onToggle={toggleGroup}
            />
            <div className="chapter-list">
              {group.items.map((chapter) => {
                const checked = selectedSet.has(chapter.id);
                return (
                  <label
                    key={chapter.id}
                    className={checked ? "chapter-chip selected" : "chapter-chip"}
                  >
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={() => toggle(chapter.id)}
                    />
                    <span>{chapter.name}</span>
                    <span className="chapter-count">{chapter.testEligibleCount}</span>
                  </label>
                );
              })}
            </div>
          </div>
        ))}
        {groups.length === 0 && (
          <p className="empty-note">No chapters match “{search}”.</p>
        )}
      </div>
      <p className="field-footnote">
        {selected.length} of {chapters.length} chapters selected. Counts show
        test-eligible questions.
      </p>
    </section>
  );
}

function GroupToggle({
  label,
  ids,
  selected,
  chapters,
  onToggle,
}: {
  label: string;
  ids: string[];
  selected: Set<string>;
  chapters: ChapterEntry[];
  onToggle: (ids: string[], checked: boolean) => void;
}) {
  const ref = useRef<HTMLInputElement>(null);
  const selectedCount = ids.filter((id) => selected.has(id)).length;
  const allSelected = ids.length > 0 && selectedCount === ids.length;
  const someSelected = selectedCount > 0 && !allSelected;

  useEffect(() => {
    if (ref.current) ref.current.indeterminate = someSelected;
  }, [someSelected]);

  const available = chapters.reduce(
    (sum, chapter) => sum + chapter.testEligibleCount,
    0,
  );

  return (
    <label className="chapter-group-toggle">
      <input
        ref={ref}
        type="checkbox"
        checked={allSelected}
        aria-label={`Select all ${label} chapters`}
        onChange={(event) => onToggle(ids, event.target.checked)}
      />
      <span className="eyebrow">{label}</span>
      <span className="chapter-group-count">
        {selectedCount}/{ids.length} · {available} questions
      </span>
    </label>
  );
}
