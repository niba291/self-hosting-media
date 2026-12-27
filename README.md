# self-hosting-media

Self-hosted media library for watching series, movies, videos and shorts from
your phone. A Rust/Axum backend scans a configured media folder (`SCAN_ROOT`),
mirrors the catalog into SQLite, streams video with `Range` support and serves
cached thumbnails/banners with `ffmpeg`. An Expo (React Native) app provides
the catalog UI and player.

## Features

- Automatic catalog ingestion from folder structure: each subdirectory becomes a
  container and its videos are added automatically.
- Import on startup and a debounced filesystem watcher, with SSE events
  (`/api/events`) so the app refreshes itself.
- HTTP video streaming with `Range`/`If-Range`, ETag and `HEAD`.
- Thumbnails and 1280×720 banners from sidecars, episode fallback and `ffmpeg`
  generation with disk cache and ETag/304.
- Watch progress, continue watching, favorites (sorted by most recently
  favorited), manual tag filtering and description/links/manual-tag editing via
  `PATCH /api/media/{id}`.
- Expo app with Home, Favorites, Library, Detail, fullscreen Player, Shorts and
  Settings (editable server URL, primary color, container visibility).
- Docker Compose deployment for the backend.

> **Security:** there are no users or authentication. It is intended for a
> trusted LAN or Tailscale network. **Do not expose the service to the
> internet.** Anyone with access to the URL can view the catalog and edit watch
> state/metadata. Media files are mounted **read-only**;
> the app never modifies or deletes them.

## Install the app (Android)

Download the latest APK from
[GitHub Releases](https://github.com/niba291/self-hosting-media/releases/latest)
and install it on your Android device (allow install from unknown sources). On
first launch, open **Settings** and set the server URL (for example
`http://192.168.1.71:8081`). The app also runs on web (`npm run build`).

## Quick start (Docker)

Requirements: Docker + Docker Compose on the server. The image includes
`ffmpeg` and `ffprobe`.

```bash
cp .env.example .env
# Edit .env:
#   MEDIA_ROOT  host folder with your media (mounted read-only at /srv/data)
#   SCAN_ROOT   collections folder inside the container (default /srv/data/folders)
docker compose up -d --build

curl -fsS http://localhost:8081/api/health
```

Imports run automatically at startup and whenever the media folder changes
(when `WATCH_LIBRARY=true`).

Put each collection inside a subdirectory of `$MEDIA_ROOT/folders` (or the
folder configured in `SCAN_ROOT`). Each subdirectory becomes a container;
videos inherit its tags, and loose videos directly in the scan root are ignored.
SQLite and the thumbnail cache live in `./data` next to
`docker-compose.yml`.

## Frontend

Requirements: Node.js 22+ and npm (the repo has `package-lock.json`; do not use
bun). The backend must be reachable from the device (same LAN/Wi-Fi or
Tailscale).

```bash
cd frontend
npm install
EXPO_PUBLIC_API_URL=http://127.0.0.1:8081 npm start
```

The URL defaults to `http://127.0.0.1:8081` when `EXPO_PUBLIC_API_URL` is not
set and can also be changed at runtime in **Settings** (persisted on device).

Common scripts from `frontend/`:

```bash
npm start           # dev server (QR for Expo Go)
npm run android     # open on Android
npm run ios         # open on iOS
npm run web         # open in the browser
npm run tunnel      # ngrok tunnel
npm run lint        # expo lint
npm run typecheck   # tsc --noEmit --noUnusedLocals --noUnusedParameters
npm test            # Jest unit tests
npm run build       # export web build
npm run apk         # EAS preview Android build
```

## Documentation

- [`docs/api.md`](./docs/api.md) — HTTP API contract

## Repository layout

```
backend/            Rust/Axum API + SQLite (Dockerfile, migrations, modules, tests)
frontend/           Expo SDK 58 app (routes in src/app, components, hooks, tests)
docs/               api.md, refactor-plan.md, archive/
docker-compose.yml  Backend deployment
.env.example        Environment template for Docker Compose
```
