-- Create users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    full_name VARCHAR(255),
    phone_number VARCHAR(50),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create posts table
CREATE TABLE posts (
    id SERIAL PRIMARY KEY,
    slug VARCHAR(255) UNIQUE NOT NULL,
    post_type VARCHAR(50) NOT NULL DEFAULT 'post',
    sort_order INTEGER NOT NULL DEFAULT 0,
    meta_data JSONB,
    page_key VARCHAR(100),
    section_key VARCHAR(100),
    status VARCHAR(50) NOT NULL DEFAULT 'draft',
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP NOT NULL
);

-- Create post_translations table
CREATE TABLE post_translations (
    id SERIAL PRIMARY KEY,
    post_id INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    language_code VARCHAR(10) NOT NULL,
    title VARCHAR(255) NOT NULL,
    content TEXT NOT NULL,
    UNIQUE(post_id, language_code)
);

-- Insert a default admin user (password: admin123)
-- Hash generated for generic bcrypt setup. We'll add this manually or through a seed script later if needed.
-- We can add a simple default admin for testing purposes.
-- password_hash for 'admin123' is '$2b$12$L8V0uG03NIfaC6T136K2d.dMAs.66/3a/T7hS.r5O8Fqf0cK21Fp2'
INSERT INTO users (username, password_hash, full_name)
VALUES ('admin', $$\$2b\$12\$L8V0uG03NIfaC6T136K2d.dMAs.66/3a/T7hS.r5O8Fqf0cK21Fp2$$, 'Administrator')
ON CONFLICT (username) DO UPDATE
SET password_hash = EXCLUDED.password_hash,
    full_name = EXCLUDED.full_name;
