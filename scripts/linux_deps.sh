#!/usr/bin/env bash
# What building (and smoke-testing) the desktop app needs on Debian and Ubuntu.
#   linux_deps.sh [folder that keeps the downloaded packages]
set -euo pipefail

packages=(
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev
  patchelf xdg-utils file xvfb xauth dbus-x11
)
# A package server that hangs once held up a release for 26 minutes: give up on a silent
# connection after 15 seconds, and on the whole thing after 5 minutes, then start over.
apt=(sudo timeout 300 apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=15 -o Acquire::https::Timeout=15)
if [ -n "${1:-}" ]; then
  mkdir -p "$1/partial"
  apt+=(-o "Dir::Cache::archives=$1" -o APT::Keep-Downloaded-Packages=true -o APT::Sandbox::User=root)
fi

for try in 1 2 3; do
  if "${apt[@]}" update && "${apt[@]}" install -y --no-install-recommends "${packages[@]}"; then
    # Readable for whoever keeps the folder.
    [ -z "${1:-}" ] || sudo chown -R "$(id -u):$(id -g)" "$1"
    exit 0
  fi
  echo "attempt $try failed"
  sleep $((try * 10))
done
exit 1
