-- Support Reddit-style multi-level nested comments with soft delete & reply counter

ALTER TABLE comments
    ADD COLUMN IF NOT EXISTS parent_id UUID REFERENCES comments(id) ON DELETE CASCADE,
    ADD COLUMN IF NOT EXISTS root_id UUID REFERENCES comments(id) ON DELETE CASCADE,
    ADD COLUMN IF NOT EXISTS depth INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS reply_count INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS is_deleted BOOLEAN NOT NULL DEFAULT false;

-- Indexes for fast pagination of root comments & replies at any depth
CREATE INDEX IF NOT EXISTS idx_comments_post_parent_created
    ON comments (post_id, parent_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_comments_parent_created
    ON comments (parent_id, created_at ASC);

CREATE INDEX IF NOT EXISTS idx_comments_root_created
    ON comments (root_id, created_at ASC);

-- Trigger to automatically maintain direct reply_count on parent comments
CREATE OR REPLACE FUNCTION update_comment_reply_count() RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' AND NEW.parent_id IS NOT NULL THEN
        UPDATE comments SET reply_count = reply_count + 1 WHERE id = NEW.parent_id;
    ELSIF TG_OP = 'DELETE' AND OLD.parent_id IS NOT NULL THEN
        UPDATE comments SET reply_count = GREATEST(reply_count - 1, 0) WHERE id = OLD.parent_id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trigger_comment_reply_count ON comments;
CREATE TRIGGER trigger_comment_reply_count
    AFTER INSERT OR DELETE ON comments
    FOR EACH ROW EXECUTE PROCEDURE update_comment_reply_count();
