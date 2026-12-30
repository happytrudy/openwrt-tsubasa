#!/bin/sh
set -eu
for cpu in x86_64 aarch64; do
 target=$cpu-unknown-linux-musl
 RUSTFLAGS='-C linker=rust-lld' cargo build --locked --release --target "$target"
 cp target/$target/release/tsb bin/tsb-$cpu
done
(cd bin && sha256sum tsb-* > SHA256SUMS)
