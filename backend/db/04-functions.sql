-- ═══════════════════════════════════════════════════════════════
-- 04 — Functions
-- ═══════════════════════════════════════════════════════════════
-- Requires: 01-extensions-roles.sql, 02-tables.sql
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/04-functions.sql
-- ═══════════════════════════════════════════════════════════════

-- ─────────────────────────────────────────────
-- Auto-update updated_at timestamp (used by triggers)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- ─────────────────────────────────────────────
-- Hash a password using bcrypt (pgcrypto)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION hash_password(plain_password TEXT)
RETURNS TEXT AS $$
BEGIN
    RETURN crypt(plain_password, gen_salt('bf', 12));
END;
$$ LANGUAGE plpgsql IMMUTABLE;

-- ─────────────────────────────────────────────
-- Verify a password against its hash
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION verify_password(plain_password TEXT, stored_hash TEXT)
RETURNS BOOLEAN AS $$
BEGIN
    RETURN crypt(plain_password, stored_hash) = stored_hash;
END;
$$ LANGUAGE plpgsql IMMUTABLE;

-- ─────────────────────────────────────────────
-- Hash an API key (SHA-256)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION hash_api_key(api_key TEXT)
RETURNS TEXT AS $$
BEGIN
    RETURN encode(digest(api_key, 'sha256'), 'hex');
END;
$$ LANGUAGE plpgsql IMMUTABLE;

-- ─────────────────────────────────────────────
-- Update device last_seen_at on new reading
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION update_device_last_seen()
RETURNS TRIGGER AS $$
BEGIN
    UPDATE devices
    SET last_seen_at = NEW.received_at
    WHERE device_id = NEW.device_id;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- ─────────────────────────────────────────────
-- Get device statistics (for dashboard)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION get_device_stats(p_device_id VARCHAR)
RETURNS TABLE (
    total_readings  BIGINT,
    first_reading   TIMESTAMPTZ,
    last_reading    TIMESTAMPTZ,
    avg_power       DOUBLE PRECISION,
    max_power       DOUBLE PRECISION,
    min_power       DOUBLE PRECISION,
    total_energy_latest DOUBLE PRECISION
) AS $$
BEGIN
    RETURN QUERY
    SELECT
        COUNT(*)::BIGINT,
        MIN(dr.timestamp),
        MAX(dr.timestamp),
        AVG(dr.power),
        MAX(dr.power),
        MIN(dr.power),
        (SELECT dr2.total_energy
         FROM device_readings dr2
         WHERE dr2.device_id = p_device_id
         ORDER BY dr2.timestamp DESC
         LIMIT 1)
    FROM device_readings dr
    WHERE dr.device_id = p_device_id;
END;
$$ LANGUAGE plpgsql STABLE;

-- ─────────────────────────────────────────────
-- Get readings for a time range (with downsampling)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION get_readings_in_range(
    p_device_id     VARCHAR,
    p_start         TIMESTAMPTZ,
    p_end           TIMESTAMPTZ,
    p_interval_mins INTEGER DEFAULT 15  -- downsample to N-minute averages
)
RETURNS TABLE (
    bucket          TIMESTAMPTZ,
    avg_power       DOUBLE PRECISION,
    avg_voltage_ln  DOUBLE PRECISION,
    avg_current     DOUBLE PRECISION,
    avg_frequency   DOUBLE PRECISION,
    avg_power_factor DOUBLE PRECISION,
    max_power       DOUBLE PRECISION,
    min_power       DOUBLE PRECISION,
    reading_count   BIGINT
) AS $$
BEGIN
    RETURN QUERY
    SELECT
        date_trunc('hour', dr.timestamp)
            + (FLOOR(EXTRACT(MINUTE FROM dr.timestamp) / p_interval_mins) * p_interval_mins)
              * INTERVAL '1 minute'                     AS bucket,
        AVG(dr.power)                                   AS avg_power,
        AVG(dr.voltage_ln)                              AS avg_voltage_ln,
        AVG(dr.phase_l1_current)                        AS avg_current,
        AVG(dr.frequency)                               AS avg_frequency,
        AVG(dr.power_factor)                            AS avg_power_factor,
        MAX(dr.power)                                   AS max_power,
        MIN(dr.power)                                   AS min_power,
        COUNT(*)::BIGINT                                AS reading_count
    FROM device_readings dr
    WHERE dr.device_id = p_device_id
      AND dr.timestamp >= p_start
      AND dr.timestamp < p_end
    GROUP BY bucket
    ORDER BY bucket;
END;
$$ LANGUAGE plpgsql STABLE;

-- ─────────────────────────────────────────────
-- Record an audit event
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION log_audit_event(
    p_event_type VARCHAR,
    p_actor      VARCHAR DEFAULT NULL,
    p_target     VARCHAR DEFAULT NULL,
    p_detail     JSONB   DEFAULT NULL,
    p_ip         INET    DEFAULT NULL
)
RETURNS BIGINT AS $$
DECLARE
    new_id BIGINT;
BEGIN
    INSERT INTO audit_log (event_type, actor, target, detail, ip_address)
    VALUES (p_event_type, p_actor, p_target, p_detail, p_ip)
    RETURNING id INTO new_id;
    RETURN new_id;
END;
$$ LANGUAGE plpgsql;

-- ─────────────────────────────────────────────
-- Purge old readings (data retention)
-- ─────────────────────────────────────────────
CREATE OR REPLACE FUNCTION purge_old_readings(retention_days INTEGER DEFAULT 365)
RETURNS BIGINT AS $$
DECLARE
    deleted_count BIGINT;
BEGIN
    DELETE FROM device_readings
    WHERE timestamp < NOW() - (retention_days || ' days')::INTERVAL;
    GET DIAGNOSTICS deleted_count = ROW_COUNT;

    PERFORM log_audit_event(
        'data_purged',
        'system',
        'device_readings',
        jsonb_build_object('retention_days', retention_days, 'deleted_rows', deleted_count)
    );

    RETURN deleted_count;
END;
$$ LANGUAGE plpgsql;
