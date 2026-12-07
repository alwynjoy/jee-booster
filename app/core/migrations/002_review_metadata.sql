-- P4: content review metadata imported from the seed pack.
ALTER TABLE questions ADD COLUMN crop_status TEXT NOT NULL DEFAULT 'ok';
ALTER TABLE questions ADD COLUMN crop_issues TEXT NOT NULL DEFAULT '[]';
ALTER TABLE questions ADD COLUMN figure_status TEXT NOT NULL DEFAULT 'no_figures';
ALTER TABLE questions ADD COLUMN figure_issues TEXT NOT NULL DEFAULT '[]';
ALTER TABLE questions ADD COLUMN reviewed INTEGER NOT NULL DEFAULT 0;
