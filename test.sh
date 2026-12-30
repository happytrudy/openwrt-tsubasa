#!/bin/sh
set -eu
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
export T=$t PATH="$t:$PATH"
d="$t/app 'one"
mkdir "$d" "$t/src"
cp Cargo.* yamabiko.init "$t/"
sed "s|/etc/init.d/yamabiko|$t/service|" src/main.rs > "$t/src/main.rs"
ln -s "$d/tsb" "$t/tsb"
cat > "$t/wget" <<'END'
#!/bin/sh
case "$3" in
 */latest) cp "$T/json" "$2" ;;
 *) cp "$T/pkg" "$2" ;;
esac
END
printf '%s
' '#!/bin/sh' 'echo "$@" >> "$T/events"' > "$t/logread"
chmod +x "$t/wget" "$t/logread"
cp "$1" "$t/json"
cp "$2" "$t/pkg"
sed -i '1c #!/bin/sh' "$t/yamabiko.init"
sed -i '2i echo "$@" >> "$T/events"' "$t/yamabiko.init"
# Compile with a stand-in for rc.common.
cargo build --locked --manifest-path "$t/Cargo.toml"
cp "$t/target/debug/tsb" "$d/tsb"
cd /tmp
tsb --install | grep -F "$d/yamabiko.yaml"
. "$t/service"
[ "$ROOT" = "$d" ]
"$d/yamabiko" -init -config "$d/yamabiko.yaml" </dev/null
cp "$d/yamabiko.yaml" "$t/original"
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
' | tsb > "$t/out"
grep 请输入 "$t/out"
cat "$t/events"
[ "$(grep -c '^restart$' "$t/events")" = 3 ]
grep '^stop$' "$t/events"
grep '^-e yamabiko' "$t/events"
cmp "$t/original" "$d/yamabiko.yaml"
: > "$t/pkg"
if tsb --install; then exit 1; fi
[ -x "$d/yamabiko" ]
