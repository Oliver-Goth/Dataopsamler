-- ═══════════════════════════════════════════════════════════════
-- 02 — Tables
-- ═══════════════════════════════════════════════════════════════
-- Requires: 01-extensions-roles.sql
--
-- Usage:
--   docker exec -i iot-postgres psql -U iot_user -d iot_platform < backend/db/02-tables.sql
-- ═══════════════════════════════════════════════════════════════

-- ─────────────────────────────────────────────
-- 1. Users — dashboard / API users (JWT auth)
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS users (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username        VARCHAR(100)  NOT NULL UNIQUE,
    password_hash   TEXT          NOT NULL,
    display_name    VARCHAR(200),
    email           VARCHAR(255)  UNIQUE,
    role            VARCHAR(50)   NOT NULL DEFAULT 'viewer',  -- admin, operator, viewer
    is_active       BOOLEAN       NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE  users IS 'Dashboard and API users authenticated via JWT';
COMMENT ON COLUMN users.role IS 'User role: admin, operator, viewer';
COMMENT ON COLUMN users.password_hash IS 'bcrypt hash via pgcrypto crypt()';

-- ─────────────────────────────────────────────
-- 2. Devices — registered IoT devices
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS devices (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    device_id       VARCHAR(100)  NOT NULL UNIQUE,  -- human-readable ID (e.g., "device-001")
    name            VARCHAR(200),
    description     TEXT,
    location        VARCHAR(300),
    is_active       BOOLEAN       NOT NULL DEFAULT TRUE,
    last_seen_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE  devices IS 'Registered IoT electricity meter devices';
COMMENT ON COLUMN devices.device_id IS 'Unique device identifier set during installation';

-- ─────────────────────────────────────────────
-- 3. API Keys — device authentication tokens
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS api_keys (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    key_hash        TEXT          NOT NULL UNIQUE,  -- SHA-256 hash of the actual key
    key_prefix      VARCHAR(8)   NOT NULL,          -- first 8 chars for identification
    label           VARCHAR(200),
    device_id       UUID          REFERENCES devices(id) ON DELETE CASCADE,
    scopes          TEXT[]        NOT NULL DEFAULT '{"device:write"}',
    is_active       BOOLEAN       NOT NULL DEFAULT TRUE,
    expires_at      TIMESTAMPTZ,
    last_used_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE  api_keys IS 'API keys for device-to-backend authentication';
COMMENT ON COLUMN api_keys.key_hash IS 'SHA-256 hash — the plaintext key is never stored';
COMMENT ON COLUMN api_keys.key_prefix IS 'First 8 chars of the key for display/identification';

-- ─────────────────────────────────────────────
-- 4. Device Readings — electricity meter data
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS device_readings (
    id                  BIGSERIAL       PRIMARY KEY,
    device_id           VARCHAR(100)    NOT NULL,
    timestamp           TIMESTAMPTZ     NOT NULL,
    received_at         TIMESTAMPTZ     NOT NULL DEFAULT NOW(),

    -- Energy
    total_energy        DOUBLE PRECISION NOT NULL,

    -- System measurements
    power               DOUBLE PRECISION NOT NULL,
    apparent_power      DOUBLE PRECISION NOT NULL,
    reactive_power      DOUBLE PRECISION NOT NULL,
    voltage_ln          DOUBLE PRECISION NOT NULL,
    voltage_ll          DOUBLE PRECISION NOT NULL,
    power_factor        DOUBLE PRECISION NOT NULL,
    frequency           DOUBLE PRECISION NOT NULL,
    phase_sequence      INTEGER          NOT NULL,

    -- Line voltages
    voltage_l1_l2       DOUBLE PRECISION NOT NULL,
    voltage_l2_l3       DOUBLE PRECISION NOT NULL,
    voltage_l3_l1       DOUBLE PRECISION NOT NULL,

    -- Phase L1
    phase_l1_voltage    DOUBLE PRECISION NOT NULL,
    phase_l1_current    DOUBLE PRECISION NOT NULL,

    -- ET series (optional)
    et_current_neutral  DOUBLE PRECISION,
    et_run_hours        DOUBLE PRECISION,

    -- Foreign key to devices table
    CONSTRAINT fk_device
        FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE CASCADE
);

COMMENT ON TABLE device_readings IS 'Raw electricity meter readings from IoT devices';

-- ─────────────────────────────────────────────
-- 5. Audit Log — track important actions
-- ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS audit_log (
    id              BIGSERIAL       PRIMARY KEY,
    event_type      VARCHAR(50)     NOT NULL,  -- login, logout, device_registered, config_changed, etc.
    actor           VARCHAR(200),              -- username or device_id
    target          VARCHAR(200),              -- affected resource
    detail          JSONB,
    ip_address      INET,
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE audit_log IS 'Security and operational audit trail';
