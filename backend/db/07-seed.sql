-- =================================================================
-- 07 - Seed Data
-- =================================================================
-- Requires: 01-extensions-roles.sql, 02-tables.sql
--
-- Inserts a demo device. Dashboard users must be created separately.
-- Safe to re-run (uses ON CONFLICT DO NOTHING).
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/07-seed.sql
-- =================================================================

-- Default demo device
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
