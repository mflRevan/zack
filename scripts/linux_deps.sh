#!/usr/bin/env bash
# What building (and smoke-testing) the desktop app needs on Debian and Ubuntu.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev \
  patchelf xdg-utils file xvfb xauth dbus-x11
