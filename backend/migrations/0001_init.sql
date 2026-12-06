CREATE TABLE accounts (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('premium', 'non_premium')),
    username TEXT NOT NULL,
    password_hash TEXT,
    mojang_uuid TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Premium accounts are identified by Mojang UUID, non-premium by username;
-- each namespace is unique on its own so they never collide (spec section 7).
CREATE UNIQUE INDEX idx_accounts_username_non_premium
    ON accounts (username) WHERE kind = 'non_premium';
CREATE UNIQUE INDEX idx_accounts_mojang_uuid_premium
    ON accounts (mojang_uuid) WHERE kind = 'premium';

CREATE TABLE instances (
    id TEXT PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    tagline TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    logo_url TEXT NOT NULL DEFAULT '',
    background_url TEXT NOT NULL DEFAULT '',
    minecraft_version TEXT NOT NULL,
    loader_kind TEXT NOT NULL,
    loader_version TEXT NOT NULL,
    modpack_version TEXT NOT NULL DEFAULT '0.0.0',
    mod_count INTEGER,
    java_version INTEGER NOT NULL DEFAULT 17,
    recommended_memory_mb INTEGER NOT NULL DEFAULT 4096,
    download_size_bytes INTEGER NOT NULL DEFAULT 0,
    availability TEXT NOT NULL DEFAULT 'active' CHECK (availability IN ('active', 'maintenance', 'suspended')),
    manifest_json TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE news (
    id TEXT PRIMARY KEY,
    instance_id TEXT REFERENCES instances(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    excerpt TEXT NOT NULL DEFAULT '',
    body TEXT NOT NULL DEFAULT '',
    image_url TEXT NOT NULL DEFAULT '',
    link TEXT,
    featured INTEGER NOT NULL DEFAULT 0,
    published_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE eac_alerts (
    id TEXT PRIMARY KEY,
    account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
    instance_id TEXT REFERENCES instances(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('unknown_file', 'modified_file', 'missing_file', 'forbidden_resource_pack', 'check_error', 'possible_manipulation')),
    detail TEXT NOT NULL DEFAULT '',
    file_path TEXT,
    result TEXT NOT NULL DEFAULT 'informative' CHECK (result IN ('informative', 'suspicious', 'blocked', 'reviewed')),
    reviewed INTEGER NOT NULL DEFAULT 0,
    admin_notes TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
