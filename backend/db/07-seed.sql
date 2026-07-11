-- =================================================================
-- 07 - Seed Data
-- =================================================================
-- Requires: 01-extensions-roles.sql, 02-tables.sql
--
-- Inserts default admin user and demo device.
-- Safe to re-run (uses ON CONFLICT DO NOTHING).
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/07-seed.sql
-- =================================================================

-- Default admin user (password: changeme) — CHANGE IN PRODUCTION
INSERT INTO users (username, password_hash, display_name, role)
VALUES (
    'admin',
    crypt('changeme', gen_salt('bf', 12)),
    'Administrator',
    'admin'
) ON CONFLICT (username) DO NOTHING;

-- Default device (matches .env.example DEVICE_ID)
INSERT INTO devices (device_id, name, description)
VALUES (
    'device-001',
    'Default Meter',
    'Default device created by init script'
) ON CONFLICT (device_id) DO NOTHING;

-- =================================================================
-- Verification
-- =================================================================
DO $$
DECLARE
    tbl_count INTEGER;
    fn_count  INTEGER;
BEGIN
    SELECT COUNT(*) INTO tbl_count
    FROM information_schema.tables
    WHERE table_schema = 'public' AND table_type = 'BASE TABLE';

    SELECT COUNT(*) INTO fn_count
    FROM information_schema.routines
    WHERE routine_schema = 'public' AND routine_type = 'FUNCTION';

    RAISE NOTICE '==========================================';
    RAISE NOTICE '  Database ready';
    RAISE NOTICE '  Tables:    %', tbl_count;
    RAISE NOTICE '  Functions: %', fn_count;
    RAISE NOTICE '==========================================';
END
$$;
