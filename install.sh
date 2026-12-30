#!/bin/sh
set -eu
[ "$(id -u)" = 0 ] || { echo '请用 root 执行'; exit 1; }
case $(uname -m) in
 x86_64|amd64) name=tsb-x86_64 ;;
 aarch64|arm64) name=tsb-aarch64 ;;
 *) echo '仅支持 x86_64 和 ARM64'; exit 1 ;;
esac
root=$(pwd -P)
url=https://gh-proxy.org/https://raw.githubusercontent.com/happytrudy/openwrt-tsubasa/main/bin
work=$(mktemp -d ./.tsb.XXXXXX)
trap 'rm -rf "$work"' EXIT
(
 cd "$work"
 wget -O sums "$url/SHA256SUMS"
 grep "  $name$" sums > check
 wget -O "$name" "$url/$name"
 sha256sum -c check
 chmod 755 "$name"
)
[ ! -d ./tsb ] || exit 1
mv -f "$work/$name" ./tsb
if [ "$root" != /usr/bin ]; then ln -sf "$root/tsb" /usr/bin/tsb; fi
./tsb --install
