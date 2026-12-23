-- How the project's house is drawn: a HouseStyle.
ALTER TABLE projects ADD COLUMN house TEXT NOT NULL DEFAULT 'cottage';
