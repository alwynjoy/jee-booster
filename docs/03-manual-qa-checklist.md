# Manual Release QA Checklist

**Purpose:** Replace browser-automation E2E with a repeatable manual gate for UI, packaged builds and installer behaviour.

Run once per release candidate on both macOS and Windows unless a step is platform-specific.

---

## 1. Install and launch

- [ ] Installer completes without errors.
- [ ] App launches to the Home screen.
- [ ] No missing-asset or CSP errors in the console/logs.
- [ ] Seed content pack imports on first run.
- [ ] App relaunches and opens normally.
- [ ] Data directory is created in the expected OS location.

## 2. Content and question rendering

- [ ] Chapter list loads with counts.
- [ ] Question text renders with KaTeX.
- [ ] MCQ options render correctly.
- [ ] Numerical input renders.
- [ ] Figure images render from bundled assets.
- [ ] Imported `.jeepack` figure renders on Windows and macOS.
- [ ] Source-image fallback renders for a flagged question.
- [ ] “View original” opens the source crop.
- [ ] No leftover watermark is visible in sampled figures.
- [ ] Video solution link opens the expected URL.

## 3. Mini Mock builder

- [ ] Defaults are 10 questions / 25 minutes, all chapters, JEE weightage, 80/20.
- [ ] Time-available control recalculates question count.
- [ ] Chapter scope can be changed.
- [ ] JEE / Equal / Custom weightage all work.
- [ ] MCQ-only and Numerical-only modes work.
- [ ] Coverage progress is displayed.
- [ ] Insufficient-pool warning appears and caps correctly.
- [ ] Preview distribution matches the generated test.

## 4. Chapter-wise builder

- [ ] Multi-chapter selection works.
- [ ] Chapter search works.
- [ ] Available counts are correct.
- [ ] Weightage within selected chapters works.
- [ ] Exam/Practice toggle works.
- [ ] Per-chapter allocation preview is correct.

## 5. Custom builder

- [ ] Collection and year filters work.
- [ ] Manual per-chapter counts work.
- [ ] “Distribute by JEE weights” and “Distribute equally” work.
- [ ] Remaining-question counter is correct.
- [ ] MCQ/numerical mix is respected.
- [ ] Question order options work.
- [ ] Video-only and diagram filters work.
- [ ] Weak-chapter filter works with history data.
- [ ] Timed/untimed and marking options work.

## 5A. Rank Booster builder

- [ ] Rank Booster appears as a separate mode.
- [ ] Only C11 questions are available.
- [ ] 16 Rank Booster chapters and counts are correct.
- [ ] Its coverage cycle is independent from Mini Mock/Chapter-wise/Custom.
- [ ] MCQ/MSQ/numerical mix works.
- [ ] Written solution displays in review.
- [ ] Rank Booster questions do not appear in yearly pools unless Custom is used.

## 6. Coverage and no-repeat

- [ ] A question does not repeat before its scope is exhausted.
- [ ] Partial-pass selection leaves remaining questions for the next test.
- [ ] Newly imported questions appear before repeats.
- [ ] Cap appears instead of silently borrowing from a higher cycle.
- [ ] Reset coverage starts a new pass without losing history.
- [ ] Revision attempts do not change fresh-test coverage.
- [ ] Practice re-check does not double-count coverage or mistakes.

## 7. Exam interface

- [ ] Section A and Section B display correctly.
- [ ] Timer counts down.
- [ ] Palette statuses update: not visited, not answered, answered, marked, answered & marked.
- [ ] Save & Next, Clear, Mark for Review, Previous and Next work.
- [ ] MCQ selection and deselection work.
- [ ] MSQ multi-selection and exact-set scoring work.
- [ ] Numerical keypad accepts valid input and rejects invalid input.
- [ ] Figure zoom works.
- [ ] Submit summary is correct.
- [ ] Forced close and reopen resumes the attempt with the correct remaining time.
- [ ] Auto-submit occurs at zero.
- [ ] No answer or solution is visible before submit.

## 8. Practice

- [ ] Practice starts from the selected chapter(s).
- [ ] Check answer reveals correctness and solution.
- [ ] Practice session survives app restart.
- [ ] Re-checking the same item does not create a duplicate mistake.
- [ ] Coverage advances only once for the item.

## 9. Results and review

- [ ] Score and max marks are correct.
- [ ] Correct/incorrect/unattempted counts are correct.
- [ ] Accuracy and time are correct.
- [ ] Chapter breakdown is correct.
- [ ] Palette colours match correctness.
- [ ] Review filters work.
- [ ] Correct answer and video/written solution display.
- [ ] “View original” works.
- [ ] Reattempt incorrect creates a Revision attempt.
- [ ] Revision result does not alter coverage.

## 10. History, mistakes and bookmarks

- [ ] Attempt history lists all modes and dates.
- [ ] Completed attempt can be reviewed.
- [ ] Active attempt can be resumed.
- [ ] Mistake notebook updates once per wrong item.
- [ ] Bookmark/unbookmark works from test, review and practice.
- [ ] Revision from mistakes/bookmarks preserves the source.
- [ ] Export progress creates a valid file.
- [ ] Import progress restores data on a second machine.
- [ ] Reset coverage and reset student data ask for confirmation.

## 11. Content management

- [ ] Settings groups storage details and content pack import in one panel.
- [ ] Browse opens a `.jeepack` file picker.
- [ ] Validate shows pack ID, version, new/updated/unchanged/retired, duplicates, test-eligible and asset counts.
- [ ] Invalid pack is rejected without changing the database.
- [ ] Valid pack adds/updates questions and assets.
- [ ] Home subject and question counts refresh after import.
- [ ] Corrections keep stable IDs.
- [ ] Retired question remains resolvable in old attempts.
- [ ] Dedupe report is clean after import.
- [ ] Read-only Question Browser works and report flag saves locally.
- [ ] No admin/editing/OCR route is present.

## 12. Platform-specific

### macOS
- [ ] Universal build opens on Apple Silicon.
- [ ] Universal build opens on Intel if available.
- [ ] Gatekeeper warning instructions work.

### Windows
- [ ] Installer runs on Windows 10/11 x64.
- [ ] WebView2 bootstrapper works.
- [ ] SmartScreen warning instructions work.
- [ ] Imported images render over `http://asset.localhost`.
- [ ] Optional `useHttpsScheme=true` build renders over `https://asset.localhost`.

## 13. Performance and accessibility

- [ ] App launch is under 2 seconds on a typical laptop.
- [ ] Question navigation is responsive.
- [ ] 25-question test generation completes quickly.
- [ ] Keyboard navigation works for options and primary actions.
- [ ] Focus states are visible.
- [ ] Palette statuses have accessible labels.
- [ ] Reduced motion is respected.
- [ ] Layout works at laptop and small-window widths.

## 14. Sign-off

| Platform | Tester | Date | Build | Result |
|---|---|---|---|---|
| macOS | | | | |
| Windows | | | | |

**Release decision:** Approved / Approved with notes / Rejected
