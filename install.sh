#!/bin/sh
set -eu
[ "$(id -u)" = 0 ] || { echo '请用 root 执行'; exit 1; }
case $(uname -m) in
 x86_64|amd64) name=tsb-x86_64 ;;
 aarch64|arm64) name=tsb-aarch64 ;;
 *) echo '仅支持 x86_64 和 ARM64'; exit 1 ;;
esac
root=$(pwd -P)
if [ -z "${TSB_PROXY+x}" ]; then
    if [ -f .tsb-proxy ]; then TSB_PROXY=$(cat .tsb-proxy); else TSB_PROXY=https://gh-proxy.com; fi
fi
while [ "${TSB_PROXY%/}" != "$TSB_PROXY" ]; do TSB_PROXY=${TSB_PROXY%/}; done
case "$TSB_PROXY" in
 *[[:space:]@?#]*|http:///*|https:///*) echo '加速站地址无效'; exit 1 ;;
 ''|http://?*|https://?*) ;;
 *) echo '请指定有效的 TSB_PROXY 地址'; exit 1 ;;
esac
export TSB_PROXY
url=https://raw.githubusercontent.com/happytrudy/openwrt-tsubasa/main/bin
work=$(mktemp -d ./.tsb.XXXXXX)
trap 'rm -rf "$work"' EXIT
fetch_manager() {
    wget -q -T 20 -O sums "$1$url/SHA256SUMS" || return 1
    grep "^[0-9a-f]*  $name$" sums > check || return 1
    wget -q -T 20 -O "$name" "$1$url/$name" || return 1
    sha256sum -c check >/dev/null 2>&1
}
(
 cd "$work"
 echo '正在下载 tsb…'
 if [ -z "$TSB_PROXY" ] || ! fetch_manager "$TSB_PROXY/"; then
     [ -z "$TSB_PROXY" ] || echo '加速下载失败，正在直连 GitHub…'
     fetch_manager '' || { echo 'tsb 下载或校验失败' >&2; exit 1; }
 fi
 echo 'tsb 下载成功，SHA256 校验通过'
 chmod 755 "$name"
)
[ ! -d ./tsb ] || exit 1
mv -f "$work/$name" ./tsb
if [ "$root" != /usr/bin ]; then ln -sf "$root/tsb" /usr/bin/tsb; fi
./tsb --install
