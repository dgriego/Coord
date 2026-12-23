-- What a schedule is for, and what its lines say beyond the columns every kind has.
ALTER TABLE schedules ADD COLUMN kind TEXT NOT NULL DEFAULT 'other';
UPDATE schedules SET kind = CASE
  WHEN name LIKE '%light%' THEN 'lighting' WHEN name LIKE '%plumb%' THEN 'plumbing' WHEN name LIKE '%finish%' THEN 'finishes' WHEN name LIKE '%window%' THEN 'windows'
  WHEN name LIKE '%hardware%' THEN 'hardware' WHEN name LIKE '%applianc%' THEN 'appliances' WHEN name LIKE '%furnitur%' THEN 'furniture' ELSE 'other' END;
ALTER TABLE schedule_rows ADD COLUMN details TEXT NOT NULL DEFAULT '{}';
ALTER TABLE schedule_rows ADD COLUMN image TEXT REFERENCES files(id);
-- The schedule a piece belongs on, when the studio said so. The trash keeps the same columns in the same order.
ALTER TABLE items ADD COLUMN schedule TEXT;
ALTER TABLE trash_items ADD COLUMN schedule TEXT;
