#!/bin/sh
set -e

# Without APP_KEY, generate one on first start and keep it in the storage volume.
if [ -z "$APP_KEY" ]; then
    key_file=storage/app/.app_key
    if [ ! -s "$key_file" ]; then
        (umask 077 && ./rincuma-laravel key:generate --show > "$key_file")
    fi
    APP_KEY=$(cat "$key_file")
    export APP_KEY
fi

./rincuma-laravel migrate --force
./rincuma-laravel admin:create
exec ./rincuma-laravel "$@"
