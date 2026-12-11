-- Add optional image attachment URL to comments (stored in Supabase Storage)

ALTER TABLE comments
    ADD COLUMN IF NOT EXISTS image_url TEXT;
