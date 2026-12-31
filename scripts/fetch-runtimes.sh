#!/usr/bin/env bash
set -euo pipefail
BASE="https://packages.termux.dev/apt/termux-main"
INDEX_URL="$BASE/dists/stable/main/binary-aarch64/Packages"
WORK="/tmp/nuxia-runtime"
JNI_LIBS="app/src/main/jniLibs/arm64-v8a"
ASSETS="app/src/main/assets"
mkdir -p "$WORK/debs" "$WORK/root" "$JNI_LIBS" "$ASSETS/runtime-libs" "$ASSETS/python-root" "$ASSETS/sysroot" "$ASSETS/clang-resource"
curl -fsSL "$INDEX_URL" -o "$WORK/Packages"
awk -v RS='' '{pkg="";fn="";dep="";n=split($0,l,"\n");for(i=1;i<=n;i++){if(l[i]~/^Package:/)pkg=substr(l[i],10);else if(l[i]~/^Filename:/)fn=substr(l[i],11);else if(l[i]~/^Depends:/)dep=substr(l[i],10)}if(pkg!=""&&fn!="")printf "%s\t%s\t%s\n",pkg,fn,dep}' "$WORK/Packages" > "$WORK/index.tsv"
lookup(){ awk -F'\t' -v p="$1" -v f="$2" '$1==p{print $f;exit}' "$WORK/index.tsv"; }
declare -A DONE
fetch_pkg(){ local p="$1"; [ -n "${DONE[$p]:-}" ] && return 0; DONE[$p]=1; local fn; fn=$(lookup "$p" 2); [ -z "$fn" ] && return 0; echo "  + $p"; curl -fsSL "$BASE/$fn" -o "$WORK/debs/$p.deb"; dpkg-deb -x "$WORK/debs/$p.deb" "$WORK/root"; local deps; deps=$(lookup "$p" 3); if [ -n "$deps" ]; then IFS=',' read -ra arr <<< "$deps"; for d in "${arr[@]}"; do d=$(echo "$d"|sed -E 's/\(.*\)//;s/ //g'); d="${d%%|*}"; [[ -z "$d" ]] && continue; fetch_pkg "$d"; done; fi; }
for p in nodejs python clang lld libc++ libc++abi; do echo "  $p"; fetch_pkg "$p"; done
TERMUX_USR="$WORK/root/data/data/com.termux/files/usr"
cp -L "$TERMUX_USR/bin/node" "$JNI_LIBS/libnode.so"
PY_BIN=$(ls "$TERMUX_USR/bin/python3."* 2>/dev/null|grep -vE 'config|\.py'|sort -V|head -1||true); [ -n "$PY_BIN" ] && cp -L "$PY_BIN" "$JNI_LIBS/libpython3.so"
CLANG_BIN=$(ls "$TERMUX_USR/bin/clang-"* 2>/dev/null|grep -v '\.cfg'|sort -V|head -1||true); [ -z "$CLANG_BIN" ] && CLANG_BIN="$TERMUX_USR/bin/clang"; cp -L "$CLANG_BIN" "$JNI_LIBS/libclang.so"
[ -e "$TERMUX_USR/bin/lld" ] && cp -L "$TERMUX_USR/bin/lld" "$JNI_LIBS/liblld.so"
find "$TERMUX_USR/lib" -maxdepth 1 -name '*.so*' -type f -exec cp -L {} "$ASSETS/runtime-libs/" \; 2>/dev/null||true
PY_VER_DIR=$(ls -d "$TERMUX_USR/lib/python3."* 2>/dev/null|grep -v config|sort -V|head -1||true); if [ -n "$PY_VER_DIR" ]; then PY_VER=$(basename "$PY_VER_DIR"); mkdir -p "$ASSETS/python-root/lib/$PY_VER"; cp -aL "$PY_VER_DIR/"* "$ASSETS/python-root/lib/$PY_VER/"; fi
CLANG_RES=$(ls -d "$TERMUX_USR/lib/clang/"* 2>/dev/null|sort -V|tail -1||true); [ -n "$CLANG_RES" ] && cp -aL "$CLANG_RES/"* "$ASSETS/clang-resource/"
NDK_SYSROOT="${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/sysroot"; [ -d "$NDK_SYSROOT/usr" ] && cp -aL "$NDK_SYSROOT/usr" "$ASSETS/sysroot/usr"
