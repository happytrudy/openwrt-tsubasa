#!/bin/sh
set -eu
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
export T=$t PATH="$t:$PATH"
d="$t/app 'one"
mkdir "$d" "$t/src"
cp Cargo.* yamabiko.init "$t/"
sed "s|/etc/init.d/yamabiko|$t/service|; s|/usr/bin/tsb|$t/tsb|" src/main.rs > "$t/src/main.rs"
ln -s "$d/tsb" "$t/tsb"
cat > "$t/wget" <<'END'
#!/bin/sh
case "$3" in
 https://gh-proxy.org/https://api.github.com/repos/AFK-in-RL/yamabiko/releases/latest) cp "$T/json" "$2" ;;
 https://gh-proxy.org/https://github.com/AFK-in-RL/yamabiko/releases/download/*/yamabiko-*-linux-amd64.tar.gz) cp "$T/pkg" "$2" ;;
 *) echo "下载地址不符合预期 $3" >&2; exit 1 ;;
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
    if [ "$1" = status ]; then
        if [ ! -f "$T/stopping" ]; then touch "$T/stopping"; exit 0; fi
        exit 3
    fi
    exit 0
fi
END
tail -n +2 yamabiko.init >> "$t/yamabiko.init"
# Compile with a stand-in for rc.common.
cargo build --locked --manifest-path "$t/Cargo.toml"
cp "$t/target/debug/tsb" "$d/tsb"
cd /tmp
tsb --install | grep -F "$d/yamabiko.toml"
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
' | tsb > "$t/out"
grep 请输入 "$t/out"
cat "$t/events"
[ "$(grep -c '^restart$' "$t/events")" = 3 ]
grep '^stop$' "$t/events"
grep '^-e yamabiko' "$t/events"
[ "$(grep -c '^start$' "$t/events")" = 1 ]
if grep -q '^disable$' "$t/events"; then exit 1; fi
cmp "$t/original" "$d/yamabiko.toml"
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
[ ! -e "$d/yamabiko" ]
[ ! -e "$t/service" ]
[ -f "$d/keep" ]
cmp "$t/original" "$d/yamabiko.toml"
grep 已卸载 "$t/out"
