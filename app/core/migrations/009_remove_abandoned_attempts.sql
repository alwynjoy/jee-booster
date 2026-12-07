-- P9 follow-up: abandoned attempts are not part of history.
DELETE FROM attempts WHERE status = 'abandoned';
