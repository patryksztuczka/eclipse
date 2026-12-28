#!/bin/bash
set -euo pipefail
source=/src
pacman -Syu --noconfirm --needed base-devel xorg-server-xvfb xorg-xauth xorg-xwininfo vulkan-swrast
useradd --create-home builder
cp -r "$source" /home/builder/src
chown -R builder /home/builder/src
runuser -u builder -- bash -c 'cd ~/src/packaging/arch && makepkg --nodeps -p PKGBUILD-bin'
cp /home/builder/src/packaging/arch/eclipse-panel-*.pkg.tar.zst "$source/target/bundle/"
pacman -U --noconfirm "$source"/target/bundle/eclipse-panel-*.pkg.tar.zst
"$source/packaging/opens-a-window.sh"
