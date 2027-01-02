#!/usr/bin/env bash
# Compila Cristal y arma quantum-glass.tar.gz, listo para una release.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
cargo build --release --locked --manifest-path cristal/Cargo.toml
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT; d=$t/quantum-glass; mkdir "$d"
cp -r quantum-glass parches.py capa fondos LICENSE "$d/"
cp "${CARGO_TARGET_DIR:-cristal/target}/release/quantum-cristal" "$d/"
(cd "$d" && find . -type f ! -name SHA256SUMS -printf '%P\0' | sort -z | xargs -0 sha256sum >SHA256SUMS)
tar --owner=0 --group=0 -czf quantum-glass.tar.gz -C "$t" quantum-glass
sha256sum quantum-glass.tar.gz
