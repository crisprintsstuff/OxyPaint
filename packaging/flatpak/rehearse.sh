#!/usr/bin/env bash
set -euo pipefail
id=io.github.crisprintsstuff.OxyPaint
flathub=https://dl.flathub.org/repo/flathub.flatpakrepo
bundle="dist/$ARCHIVE.flatpak"
work=$(mktemp -d)
cp packaging/flatpak/oxypaint.* "$work/"
install -m755 target/release/oxypaint "$work/oxypaint"
desktop-file-validate "$work/oxypaint.desktop"
cp "$work/oxypaint.metainfo.xml" "$work/$id.metainfo.xml"
appstreamcli validate --no-net "$work/$id.metainfo.xml"
flatpak remote-add --user --if-not-exists flathub "$flathub"
flatpak-builder --user --install-deps-from=flathub --disable-rofiles-fuse \
  --repo="$work/repo" "$work/build" "$work/oxypaint.yml"
flatpak build-bundle "$work/repo" "$bundle" "$id" --runtime-repo="$flathub"
flatpak install --user --noninteractive -y "$bundle"
actual=$(dbus-run-session -- flatpak run --user "$id" --version)
echo "$actual"
test "$actual" = "OxyPaint $VERSION"
