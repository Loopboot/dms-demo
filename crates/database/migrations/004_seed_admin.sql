INSERT OR IGNORE INTO users (name, email, password_hash, role, status)
VALUES (
    'Administrator',
    'admin@example.com',
    '$argon2id$v=19$m=19456,t=2,p=1$WP4E/g1FccBXcWXMY1ez9g$1R/1YtrvZcpAYFeZ5piihXICjA3G0O68ChWvVNvHylc',
    'admin',
    'active'
);
