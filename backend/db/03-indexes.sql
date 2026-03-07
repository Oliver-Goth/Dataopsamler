-- ═══════════════════════════════════════════════════════════════
-- 03 — Indexes
-- ═══════════════════════════════════════════════════════════════
-- Requires: 02-tables.sql
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/03-indexes.sql
-- ═══════════════════════════════════════════════════════════════

-- Readings: most queries are by device + time range
CREATE INDEX IF NOT EXISTS idx_readings_device_time
    ON device_readings (device_id, timestamp DESC);

-- Readings: received_at for recent-first queries
CREATE INDEX IF NOT EXISTS idx_readings_received
    ON device_readings (received_at DESC);

-- Devices: active devices only
CREATE INDEX IF NOT EXISTS idx_devices_active
    ON devices (is_active) WHERE is_active = TRUE;

-- API keys: lookup by hash (active only)
CREATE INDEX IF NOT EXISTS idx_api_keys_hash
    ON api_keys (key_hash) WHERE is_active = TRUE;

-- Audit log: time-based queries
CREATE INDEX IF NOT EXISTS idx_audit_created
    ON audit_log (created_at DESC);

-- Audit log: by event type
CREATE INDEX IF NOT EXISTS idx_audit_event
    ON audit_log (event_type, created_at DESC);

-- Users: active users
CREATE INDEX IF NOT EXISTS idx_users_active
    ON users (is_active) WHERE is_active = TRUE;
