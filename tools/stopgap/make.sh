#!/bin/bash
# STOPGAP. Makes the web module on a Mac that has no Rust parts for the web: the compiler makes bitcode for the Mac itself, a small tool turns it into
# WebAssembly with 64-bit memory, Apple's clang and the linker of the toolchain do the rest. Safari and older browsers cannot run such a module, so it is never published.
# Only tools/build.mjs starts this. As soon as the parts are there it takes the real way by itself: then delete this folder and the switch.
#   make.sh OUT.wasm [FEATURE]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$here/../.." && pwd)"; out="$1"; work="$root/target/stopgap${2:+-$2}"
TC="$(rustc --print sysroot)"; host="$(rustc -vV | sed -n 's/^host: //p')"
mkdir -p "$work/web/src" "$(dirname "$out")"
# The crate engine-web with another allocator and without the standard library. crates/web itself knows nothing of this.
{ echo '#![no_std]'; grep -v '^//!' "$root/crates/web/src/lib.rs" | sed 's/^mod watched;$/mod bare;/'; } > "$work/web/src/lib.rs"
grep -q '^mod bare;$' "$work/web/src/lib.rs"
cp "$here/bare.rs" "$work/web/src/bare.rs"
{ sed -e 's/^\(version\|edition\|license\|publish\)\.workspace = true$//' -e "s#\"\.\./#\"$root/crates/#" -e 's/"cdylib", "rlib"/"staticlib"/' "$root/crates/web/Cargo.toml" | sed -E -e '/^(version|edition|license|publish)\.workspace/d' -e 's/^name = "engine-web"$/name = "engine-web"\
version = "1.0.0"\
edition = "2021"/'; echo; echo '[workspace]'; sed -n '/^\[profile.release\]/,/^$/p' "$root/Cargo.toml"; } > "$work/web/Cargo.toml"
export CARGO_TARGET_DIR="$work/cargo"
export CARGO_ENCODED_RUSTFLAGS="$(printf -- '-Cno-vectorize-loops\x1f-Cno-vectorize-slp\x1f-Csave-temps=yes\x1f--remap-path-prefix=%s=.' "$root")"
rm -rf "$work/cargo/release"   # so that exactly one piece of bitcode is there
(cd "$work/web" && cargo rustc --release --offline ${2:+--features "$2"} --crate-type staticlib)
bc="$(find "$work/cargo" -name '*engine_web*.lto.after-restriction.bc' | head -1)"
[ -n "$bc" ] || { echo "stopgap: no bitcode found" >&2; exit 1; }
[ -x "$work/retarget" ] || clang -O1 -o "$work/retarget" "$here/retarget.c" "$TC/lib/libLLVM.dylib" -Wl,-rpath,"$TC/lib"
"$work/retarget" "$bc" "$work/engine.o" ask,prices,answer,answer_bytes,memory_is_full
clang --target=wasm64-unknown-unknown -O2 -mbulk-memory -fno-builtin -nostdlib -c -o "$work/base.o" "$here/base.c"
"$TC/lib/rustlib/$host/bin/gcc-ld/wasm-ld" -mwasm64 --no-entry --allow-undefined --export=ask --export=prices --export=answer --export=answer_bytes --export=memory_is_full --gc-sections -O2 --strip-all -z stack-size=1048576 -o "$out" "$work/engine.o" "$work/base.o"
rm -rf "$work/cargo/release" "$work"/*.o   # over 20 MB, and made again each time
