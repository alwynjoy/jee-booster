-- P6: practice items remember the coverage cycle they were selected from.
ALTER TABLE practice_items ADD COLUMN cycle_at_selection INTEGER NOT NULL DEFAULT 0;
