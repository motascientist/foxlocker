#!/usr/bin/env bash
# Builds the Linux release in a container: a .deb, an AppImage and an archive
# with the two programs. Needs Docker. The result is left in dist/linux/.
#
#   packaging/linux/build.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
out="$root/dist/linux"
mkdir -p "$out"
docker build --quiet --tag foxlocker-build "$here" >/dev/null
# The AppImage tools are AppImages themselves; a container has no FUSE to mount them.
docker run --rm --user "$(id -u):$(id -g)" --env HOME=/home/build --env APPIMAGE_EXTRACT_AND_RUN=1 \
  --volume "$root":/host:ro --volume "$out":/out foxlocker-build bash -euo pipefail -c '
    mkdir -p /tmp/src && cd /tmp/src
    tar -C /host --exclude=./target --exclude=./node_modules --exclude=./dist --exclude=./.git -cf - . | tar -xf -
    export CARGO_HOME=/tmp/cargo RUSTUP_HOME=/home/build/.rustup
    npm ci --no-audit --no-fund >/dev/null
    cargo build --release --locked -p foxlocker-cli
    npx tauri build --bundles deb,appimage
    version=$(grep -m1 "^version" Cargo.toml | cut -d\" -f2)
    cp target/release/bundle/deb/*.deb /out/
    cp target/release/bundle/appimage/*.AppImage /out/
    mkdir -p /tmp/pack/foxlocker-$version
    cp target/release/foxlocker target/release/fox LICENSE README.md /tmp/pack/foxlocker-$version/
    tar -C /tmp/pack -czf /out/foxlocker-$version-linux-x86_64.tar.gz foxlocker-$version
  '
ls -la "$out"
