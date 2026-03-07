-- ═══════════════════════════════════════════════════════════════
-- 01 — Extensions & Roles
-- ═══════════════════════════════════════════════════════════════
-- Prerequisites for all other scripts. Run this first.
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/01-extensions-roles.sql
-- ═══════════════════════════════════════════════════════════════

-- Extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";    -- uuid_generate_v4()
CREATE EXTENSION IF NOT EXISTS "pgcrypto";      -- gen_salt(), crypt(), digest()

-- Roles (idempotent)
DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'iot_readonly') THEN
        CREATE ROLE iot_readonly NOLOGIN;
    END IF;
    IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'iot_readwrite') THEN
        CREATE ROLE iot_readwrite NOLOGIN;
    END IF;
END
$$;
