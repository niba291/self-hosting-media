#!/bin/sh
set -e
thumb_dir="${THUMB_CACHE_DIR:-/data/thumbnails}"
mkdir -p /data "$thumb_dir"
chown -R app:app /data
exec gosu app /usr/local/bin/backend "$@"
