#!/bin/sh
set -eu
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
export T=$t PATH="$t:$PATH"
d="$t/app 'one"
mkdir "$d" "$t/src"
cp Cargo.* yamabiko.init "$t/"
sed "s|/etc/init.d/yamabiko|$t/service|; s|/usr/bin/tsb|$t/tsb|" src/main.rs > "$t/src/main.rs"
unset TSB_PROXY
cp src/download.rs "$t/src/"
sed -e "s|/usr/bin/tsb|$t/tsb|g" -e '/id -u/d' install.sh > "$t/install.sh"
cat > "$t/wget" <<'END'
#!/bin/sh
[ "$1" = -q ] && [ "$4" = -O ] || exit 1
echo "$6" >> "$T/urls"
case "$6" in
 https://down.test/*) exit 1 ;;
 https://bad.test/*) echo '<html>error</html>' > "$5"; exit 0 ;;
 https://mirror.test/*|https://override.test/*) url=${6#*test/} ;;
 *) url=$6 ;;
esac
case "$url" in
 https://raw.githubusercontent.com/happytrudy/openwrt-tsubasa/main/bin/*) cp "$T/${url##*/}" "$5" ;;
 https://api.github.com/repos/AFK-in-RL/yamabiko/releases/latest) cp "$T/json" "$5" ;;
 https://github.com/AFK-in-RL/yamabiko/releases/download/*/yamabiko-*-linux-amd64.tar.gz)
    echo 'wget noise' >&2
    bytes=$(wc -c < "$T/pkg")
    head -c "$((bytes / 2))" "$T/pkg" > "$5"
    sleep 0.3
    cp "$T/pkg" "$5" ;;
 *) exit 1 ;;
esac
END
printf '%s
' '#!/bin/sh' 'echo "$@" >> "$T/events"' > "$t/logread"
chmod +x "$t/wget" "$t/logread"
cp "$1" "$t/json"
cp "$2" "$t/pkg"
cat > "$t/yamabiko.init" <<'END'
#!/bin/sh
if [ -n "${1:-}" ]; then
    echo "$1" >> "$T/events"
    if [ "$1" = "$FAIL_ACTION" ]; then exit 1; fi
    case "$1" in
        start|restart) touch "$T/running" ;;
        stop) rm -f "$T/running" "$T/stopping" ;;
    esac
    if [ "$1" = status ]; then
        if [ -f "$T/running" ]; then echo running; exit 0; fi
        if [ ! -f "$T/stopping" ]; then touch "$T/stopping"; exit 0; fi
        exit 3
    fi
    exit 0
fi
END
tail -n +2 yamabiko.init >> "$t/yamabiko.init"
# Compile with a stand-in for rc.common.
cargo build --locked --manifest-path "$t/Cargo.toml"
cp "$t/target/debug/tsb" "$t/tsb-x86_64"
(cd "$t" && sha256sum tsb-x86_64 > SHA256SUMS)
(cd "$d" && TSB_PROXY=https://down.test/ sh "$t/install.sh") > "$t/out" 2>&1
grep -F "$d/yamabiko.toml" "$t/out"
grep -q '^https://raw.githubusercontent.com/' "$t/urls"
grep -q '^https://github.com/' "$t/urls"
: > "$t/urls"
(cd "$d" && TSB_PROXY=https://mirror.test/ sh "$t/install.sh") > "$t/out" 2>&1
[ "$(cat "$d/.tsb-proxy")" = https://mirror.test ]
[ "$(grep -c '^https://mirror.test/https://' "$t/urls")" = 4 ]
cd /tmp
set --
. "$t/service"
[ "$ROOT" = "$d" ]
if start_service > "$t/missing"; then exit 1; fi
grep -F "$d/yamabiko.toml" "$t/missing"
echo 6 | tsb > "$t/out" 2>&1
grep -F "$d/yamabiko.toml" "$t/out"
if grep -q '^start$' "$t/events"; then exit 1; fi
"$d/yamabiko" -init -config "$d/yamabiko.toml" </dev/null
procd_open_instance() { :; }
procd_close_instance() { :; }
procd_set_param() {
    if [ "$1" = command ]; then
        [ "$#" = 4 ]
        [ "$2" = "$d/yamabiko" ]
        [ "$3" = -config ]
        [ "$4" = "$d/yamabiko.toml" ]
        "$2" "$3" "$4" -check
        touch "$t/checked"
    fi
}
(start_service)
[ -f "$t/checked" ]
cp "$d/yamabiko.toml" "$t/original"
printf 'bad
1
2
3
4
n
4
y
5
6
7
n
8
6
' | tsb > "$t/out" 2>&1
if grep -q 'wget noise' "$t/out"; then exit 1; fi
for msg in 重启成功 启动成功 停止成功 更新成功 下载成功 '100%' '[45][90]%'; do grep -q "$msg" "$t/out"; done
[ "$(grep -c '^https://mirror.test/https://' "$t/urls")" = 9 ]
grep 请输入 "$t/out"
cat "$t/events"
[ "$(grep -c '^restart$' "$t/events")" = 3 ]
grep '^stop$' "$t/events"
grep '^-e yamabiko' "$t/events"
[ "$(grep -c '^start$' "$t/events")" = 1 ]
if grep -q '^disable$' "$t/events"; then exit 1; fi
cmp "$t/original" "$d/yamabiko.toml"
: > "$t/urls"
printf '%s\n' 4 n 8 | TSB_PROXY=https://down.test tsb --proxy https://override.test/ > "$t/out"
[ "$(wc -l < "$t/urls")" = 1 ]
grep -q '^https://override.test/https://api.github.com/' "$t/urls"
: > "$t/urls"
printf '%s\n' https://override.test 4 n 8 | tsb --proxy > "$t/out"
grep -q '^https://override.test/https://api.github.com/' "$t/urls"
: > "$t/urls"
printf '%s\n' 4 n 8 | TSB_PROXY='' tsb > "$t/out"
[ "$(wc -l < "$t/urls")" = 1 ]
grep -q '^https://api.github.com/' "$t/urls"
: > "$t/urls"
printf '%s\n' 4 y 8 | TSB_PROXY=https://bad.test tsb > "$t/out" 2>&1
grep -q '更新成功' "$t/out"
[ "$(grep -c '正在直连' "$t/out")" = 2 ]
[ "$(cat "$d/.tsb-proxy")" = https://mirror.test ]
printf '%s\n' 4 y 8 | FAIL_ACTION=restart tsb > "$t/out" 2>&1
if grep -q '更新成功' "$t/out"; then exit 1; fi
grep -q '执行失败' "$t/out"
: > "$t/pkg"
if tsb --install; then exit 1; fi
[ -x "$d/yamabiko" ]
touch "$d/keep"
for action in disable stop status; do
    : > "$t/events"
    printf '%s\n' 7 y 8 | FAIL_ACTION="$action" tsb > "$t/out" 2>&1
    grep -Eq '执行失败|无法确认服务已停止' "$t/out"
    [ "$(tail -1 "$t/events")" = "$action" ]
    [ -x "$d/yamabiko" ] && [ -x "$t/service" ] && [ -x "$t/tsb" ] || exit 1
done
: > "$t/events"
printf '%s\n' 7 yes 5 | tsb > "$t/out"
printf '%s\n' disable stop status status > "$t/expected"
cmp "$t/expected" "$t/events"
[ ! -L "$t/tsb" ]
[ ! -e "$d/tsb" ]
[ ! -e "$d/.tsb-proxy" ]
[ ! -e "$d/yamabiko" ]
[ ! -e "$t/service" ]
[ -f "$d/keep" ]
cmp "$t/original" "$d/yamabiko.toml"
grep 已卸载 "$t/out"
