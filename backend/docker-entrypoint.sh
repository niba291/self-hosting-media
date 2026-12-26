#!/bin/sh
set -eu

thumb_dir="${THUMB_CACHE_DIR:-/data/thumbnails}"
database_url="${DATABASE_URL:-sqlite:///data/library.db?mode=rwc}"

case "$database_url" in
  sqlite://*) db_path="${database_url#sqlite://}" ;;
  sqlite:*) db_path="${database_url#sqlite:}" ;;
  *) db_path="" ;;
esac
db_path="${db_path%%\?*}"

mkdir -p "$thumb_dir"
chown app:app "$thumb_dir"

if [ -n "$db_path" ] && [ "$db_path" != ":memory:" ]; then
  case "$db_path" in
    /*) ;;
    *) db_path="" ;;
  esac
fi

if [ -n "$db_path" ]; then
  db_dir=$(dirname "$db_path")
  mkdir -p "$db_dir"
  chown app:app "$db_dir"
  for file in "$db_path" "$db_path-wal" "$db_path-shm"; do
    if [ -e "$file" ]; then
      chown app:app "$file"
    fi
  done
fi

exec gosu app /usr/local/bin/backend "$@"
