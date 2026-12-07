#!/usr/bin/env bash
set -euo pipefail

read -r -p "Administrator username: " username
if [[ ! "$username" =~ ^[a-zA-Z0-9._-]{1,100}$ ]]; then
    echo "Username must contain 1-100 letters, digits, dots, underscores or hyphens." >&2
    exit 1
fi

read -r -s -p "New password: " password
echo
read -r -s -p "Confirm password: " confirmation
echo
if [[ "$password" != "$confirmation" ]]; then
    echo "Passwords do not match." >&2
    exit 1
fi
length=$(LC_ALL=C printf '%s' "$password" | wc -c)
if (( length < 16 || length > 72 )); then
    echo "Password must be 16-72 bytes for bcrypt." >&2
    exit 1
fi

encoded_username=$(printf '%s' "$username" | base64 | tr -d '\n')
encoded_password=$(printf '%s' "$password" | base64 | tr -d '\n')
unset password confirmation

{
    printf "\\set admin_user '%s'\n" "$encoded_username"
    printf "\\set admin_password '%s'\n" "$encoded_password"
    cat <<'SQL'
INSERT INTO users (username, password_hash, display_name, role, is_active)
VALUES (
    convert_from(decode(:'admin_user', 'base64'), 'UTF8'),
    crypt(convert_from(decode(:'admin_password', 'base64'), 'UTF8'), gen_salt('bf', 12)),
    'Administrator', 'admin', true
)
ON CONFLICT (username) DO UPDATE
SET password_hash = EXCLUDED.password_hash, role = 'admin', is_active = true;
SQL
} | docker compose exec -T postgres psql -X -v ON_ERROR_STOP=1 -U iot_user -d iot_platform

unset encoded_password
echo "Administrator created or reset."
