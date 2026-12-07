#!/bin/sh
set -eu

: "${MONITORING_USER:?MONITORING_USER is required}"
: "${MONITORING_PASSWORD:?MONITORING_PASSWORD is required}"

case "$MONITORING_PASSWORD" in
    *'
'*) echo "MONITORING_PASSWORD must not contain a newline" >&2; exit 1 ;;
esac
password_bytes=$(LC_ALL=C printf '%s' "$MONITORING_PASSWORD" | wc -c)
if [ "$password_bytes" -gt 72 ]; then
    echo "MONITORING_PASSWORD must be at most 72 bytes for bcrypt" >&2
    exit 1
fi

printf '%s\n' "$MONITORING_PASSWORD" | htpasswd -i -B -c /etc/nginx/.htpasswd "$MONITORING_USER"
