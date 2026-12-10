#!/usr/bin/env bash

set -u

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

for command_name in cargo npm; do
  if ! command -v "$command_name" >/dev/null 2>&1; then
    printf 'Error: %s is required but was not found in PATH.\n' "$command_name" >&2
    exit 1
  fi
done

if [ ! -f "$ROOT_DIR/backend/.env" ]; then
  printf 'Error: backend/.env is missing. Create it from backend/.env.example and set DATABASE_URL.\n' >&2
  exit 1
fi

if [ ! -d "$ROOT_DIR/frontend/node_modules" ]; then
  printf 'Error: frontend dependencies are missing. Run npm install in the frontend folder first.\n' >&2
  exit 1
fi

(
  cd "$ROOT_DIR/backend" || exit 1
  cargo run
) &
BACKEND_PID=$!

cleanup() {
  trap - EXIT INT TERM
  kill "$BACKEND_PID" 2>/dev/null || true
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

printf 'Backend:  http://127.0.0.1:3000\n'
printf 'Frontend: http://127.0.0.1:5173\n'
printf 'Press Ctrl+C to stop both servers.\n'

cd "$ROOT_DIR/frontend" || exit 1
npm run dev -- --host 127.0.0.1
