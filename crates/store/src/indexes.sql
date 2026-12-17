CREATE INDEX IF NOT EXISTS messages_folder_date ON messages (folder_id, date DESC);
CREATE INDEX IF NOT EXISTS messages_date ON messages (date DESC);
CREATE INDEX IF NOT EXISTS messages_msgid ON messages (message_id);
CREATE INDEX IF NOT EXISTS messages_thread ON messages (thread_key);
CREATE INDEX IF NOT EXISTS bodies_accessed ON bodies (accessed);
CREATE INDEX IF NOT EXISTS thread_tags_tag ON thread_tags (tag);
CREATE INDEX IF NOT EXISTS activity_at ON activity (at DESC);
CREATE INDEX IF NOT EXISTS activity_changeset ON activity (changeset);
