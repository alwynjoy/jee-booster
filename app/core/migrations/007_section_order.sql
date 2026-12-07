-- P8 fix: existing papers must also show Section A before Section B.
WITH ordered AS (
    SELECT aq.attempt_id,
           aq.question_id,
           ROW_NUMBER() OVER (
               PARTITION BY aq.attempt_id
               ORDER BY CASE q.type WHEN 'numerical' THEN 1 ELSE 0 END,
                        aq.position
           ) AS new_position
    FROM attempt_questions aq
    JOIN questions q ON q.id = aq.question_id
)
UPDATE attempt_questions
SET position = (
    SELECT ordered.new_position
    FROM ordered
    WHERE ordered.attempt_id = attempt_questions.attempt_id
      AND ordered.question_id = attempt_questions.question_id
);
