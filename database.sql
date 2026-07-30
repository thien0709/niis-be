---------------------------------------------------------------------------
-- PHẦN 1: TẠO CÁC BẢNG (TABLES)
---------------------------------------------------------------------------

-- 1. Bảng Users
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) UNIQUE NOT NULL,
    display_name VARCHAR(255),
    role VARCHAR(50) NOT NULL DEFAULT 'user',
    status VARCHAR(50) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- 2. Bảng Auth Identities (Lưu mật khẩu, hỗ trợ mở rộng đăng nhập bằng Google/Github sau này)
CREATE TABLE IF NOT EXISTS auth_identities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider VARCHAR(50) NOT NULL, -- VD: 'email', 'google'
    provider_user_id VARCHAR(255) NOT NULL,
    password_hash TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(provider, provider_user_id)
);

-- 3. Bảng Categories
CREATE TABLE IF NOT EXISTS categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) UNIQUE NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- 4. Bảng Posts (Gồm sẵn các cột đếm like, save, comment như trong Rust struct)
CREATE TABLE IF NOT EXISTS posts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category_id UUID REFERENCES categories(id) ON DELETE SET NULL,
    title VARCHAR(255) NOT NULL,
    slug VARCHAR(255) UNIQUE NOT NULL,
    content_markdown TEXT NOT NULL,
    cover_image_url TEXT,
    published BOOLEAN DEFAULT false,
    like_count INTEGER DEFAULT 0,
    comment_count INTEGER DEFAULT 0,
    save_count INTEGER DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- 5. Bảng Post_Likes (Lưu ai đã like bài nào)
CREATE TABLE IF NOT EXISTS post_likes (
    post_id UUID REFERENCES posts(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    PRIMARY KEY (post_id, user_id)
);

-- 6. Bảng Post_Saves (Lưu ai đã save bài nào)
CREATE TABLE IF NOT EXISTS post_saves (
    post_id UUID REFERENCES posts(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    PRIMARY KEY (post_id, user_id)
);

-- 7. Bảng Comments (Bình luận)
CREATE TABLE IF NOT EXISTS comments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    post_id UUID REFERENCES posts(id) ON DELETE CASCADE,
    author_id UUID REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);


---------------------------------------------------------------------------
-- PHẦN 2: TẠO FUNCTIONS & TRIGGERS
-- (Tự động cập nhật thời gian và đếm số lượng tương tác, Rust không cần tính toán)
---------------------------------------------------------------------------

-- Hàm tự động cập nhật thời gian updated_at
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER update_users_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE PROCEDURE update_updated_at_column();
CREATE TRIGGER update_posts_updated_at BEFORE UPDATE ON posts FOR EACH ROW EXECUTE PROCEDURE update_updated_at_column();
CREATE TRIGGER update_comments_updated_at BEFORE UPDATE ON comments FOR EACH ROW EXECUTE PROCEDURE update_updated_at_column();

-- Hàm tự động tính like_count
CREATE OR REPLACE FUNCTION update_post_like_count() RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        UPDATE posts SET like_count = like_count + 1 WHERE id = NEW.post_id;
    ELSIF TG_OP = 'DELETE' THEN
        UPDATE posts SET like_count = like_count - 1 WHERE id = OLD.post_id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER trigger_post_likes AFTER INSERT OR DELETE ON post_likes FOR EACH ROW EXECUTE PROCEDURE update_post_like_count();

-- Hàm tự động tính save_count
CREATE OR REPLACE FUNCTION update_post_save_count() RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN UPDATE posts SET save_count = save_count + 1 WHERE id = NEW.post_id;
    ELSIF TG_OP = 'DELETE' THEN UPDATE posts SET save_count = save_count - 1 WHERE id = OLD.post_id;
    END IF; RETURN NULL;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER trigger_post_saves AFTER INSERT OR DELETE ON post_saves FOR EACH ROW EXECUTE PROCEDURE update_post_save_count();

-- Hàm tự động tính comment_count
CREATE OR REPLACE FUNCTION update_post_comment_count() RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN UPDATE posts SET comment_count = comment_count + 1 WHERE id = NEW.post_id;
    ELSIF TG_OP = 'DELETE' THEN UPDATE posts SET comment_count = comment_count - 1 WHERE id = OLD.post_id;
    END IF; RETURN NULL;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER trigger_post_comments AFTER INSERT OR DELETE ON comments FOR EACH ROW EXECUTE PROCEDURE update_post_comment_count();


---------------------------------------------------------------------------
-- PHẦN 3: DỮ LIỆU MẪU (MOCK DATA)
-- Sử dụng UUID cố định để bạn dễ dàng test API qua Postman
---------------------------------------------------------------------------

-- Tạo 2 User: 1 Admin và 1 User thường
INSERT INTO users (id, username, display_name, role) VALUES 
('11111111-1111-1111-1111-111111111111', 'admin@example.com', 'Admin Đẹp Trai', 'admin'),
('22222222-2222-2222-2222-222222222222', 'user@example.com', 'Coder Mới Nhú', 'user')
ON CONFLICT (username) DO NOTHING;

-- Hash của chữ "password123" bằng bcrypt (để bạn test login với mật khẩu 'password123')
INSERT INTO auth_identities (user_id, provider, provider_user_id, password_hash) VALUES 
('11111111-1111-1111-1111-111111111111', 'email', 'admin@example.com', '$2b$12$ZwGFVnwoxsqvsWmM2oYUr.mIQiC4NOGWrWyN9rq7hd2INlBHCm8B6'),
('22222222-2222-2222-2222-222222222222', 'email', 'user@example.com', '$2b$12$ZwGFVnwoxsqvsWmM2oYUr.mIQiC4NOGWrWyN9rq7hd2INlBHCm8B6')
ON CONFLICT (provider, provider_user_id) DO NOTHING;

-- Tạo 2 Category
INSERT INTO categories (id, name, slug, description) VALUES 
('33333333-3333-3333-3333-333333333333', 'Lập trình Rust', 'lap-trinh-rust', 'Mọi thứ về ngôn ngữ Rust'),
('44444444-4444-4444-4444-444444444444', 'Web Development', 'web-development', 'Chia sẻ kiến thức Web')
ON CONFLICT (slug) DO NOTHING;

-- Tạo 1 Bài viết (Post) mẫu
INSERT INTO posts (id, author_id, category_id, title, slug, content_markdown, published) VALUES 
('55555555-5555-5555-5555-555555555555', '11111111-1111-1111-1111-111111111111', '33333333-3333-3333-3333-333333333333', 'Xin chào Rust và Axum', 'xin-chao-rust-va-axum', '## Đây là bài viết đầu tiên\n\nHọc Rust rất vui!', true)
ON CONFLICT (slug) DO NOTHING;

-- Bấm Like, Save, và Comment cho Bài viết trên để test tính năng đếm
INSERT INTO post_likes (post_id, user_id) VALUES ('55555555-5555-5555-5555-555555555555', '22222222-2222-2222-2222-222222222222') ON CONFLICT DO NOTHING;
INSERT INTO post_saves (post_id, user_id) VALUES ('55555555-5555-5555-5555-555555555555', '22222222-2222-2222-2222-222222222222') ON CONFLICT DO NOTHING;
INSERT INTO comments (post_id, author_id, content) VALUES ('55555555-5555-5555-5555-555555555555', '22222222-2222-2222-2222-222222222222', 'Bài viết hay quá anh ơi!');