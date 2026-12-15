ALTER TABLE media_tags ADD COLUMN source TEXT NOT NULL DEFAULT 'auto' CHECK (source IN ('auto','manual'));
