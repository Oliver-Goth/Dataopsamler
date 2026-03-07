-- ═══════════════════════════════════════════════════════════════
-- 05 — Triggers
-- ═══════════════════════════════════════════════════════════════
-- Requires: 02-tables.sql, 04-functions.sql
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/05-triggers.sql
-- ═══════════════════════════════════════════════════════════════

-- Auto-update updated_at on users
DROP TRIGGER IF EXISTS trg_users_updated_at ON users;
CREATE TRIGGER trg_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Auto-update updated_at on devices
DROP TRIGGER IF EXISTS trg_devices_updated_at ON devices;
CREATE TRIGGER trg_devices_updated_at
    BEFORE UPDATE ON devices
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Update device last_seen_at when a new reading arrives
DROP TRIGGER IF EXISTS trg_reading_update_device ON device_readings;
CREATE TRIGGER trg_reading_update_device
    AFTER INSERT ON device_readings
    FOR EACH ROW
    EXECUTE FUNCTION update_device_last_seen();
