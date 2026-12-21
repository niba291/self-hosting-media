ALTER TABLE watch_state ADD COLUMN favorited_at TEXT;

UPDATE watch_state
SET favorited_at = updated_at
WHERE favorite = 1;
