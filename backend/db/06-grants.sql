-- ═══════════════════════════════════════════════════════════════
-- 06 — Role Grants
-- ═══════════════════════════════════════════════════════════════
-- Requires: 01-extensions-roles.sql, 02-tables.sql
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/06-grants.sql
-- ═══════════════════════════════════════════════════════════════

-- Read-only: SELECT on all current and future tables
GRANT SELECT ON ALL TABLES IN SCHEMA public TO iot_readonly;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON TABLES TO iot_readonly;

-- Read-write: full DML + sequence usage on all current and future objects
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO iot_readwrite;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO iot_readwrite;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO iot_readwrite;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO iot_readwrite;
