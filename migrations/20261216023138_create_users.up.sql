-- Add up migration script here
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'role') THEN
        CREATE TYPE role AS ENUM ('Admin', 'Member', 'Guest');
    END IF;
END
$$;

CREATE TABLE IF NOT EXISTS users (
    id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name     VARCHAR(150) NOT NULL,
    email    VARCHAR(255) NOT NULL UNIQUE,
    photo    TEXT,
    password TEXT NOT NULL,
    role     role NOT NULL DEFAULT 'Admin'
);