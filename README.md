# NuxiaCode

[![Total Download](https://img.shields.io/github/downloads/alzzhosting/nuxiacodes/total?style=for-the-badge&label=Total%20Download&color=blue)](https://github.com/alzzhosting/nuxiacodes/releases)
[![Versi Terbaru](https://img.shields.io/github/v/release/alzzhosting/nuxiacodes?style=for-the-badge&label=Versi)](https://github.com/alzzhosting/nuxiacodes/releases/latest)

Download APK: https://github.com/alzzhosting/nuxiacodes/releases/latest

Code editor Android dengan tampilan mirip VS Code mobile. Tujuannya menulis dan menjalankan kode langsung di HP, tanpa harus membuka Termux terpisah.

## Info dasar

- Package: `com.nuxiacode`
- Versi: `0.1.2.2-stable` (versionCode 10202)
- Platform: Android 7.0+ (minSdk 24, targetSdk 34)
- Arsitektur: arm64-v8a
- Build: otomatis lewat GitHub Actions, APK tersedia di Releases

## Engine dan teknologi

- Bahasa inti: Rust, dikompilasi jadi library native (`cdylib`) lewat `cargo-ndk` dengan NDK 27
- UI: Slint 1.7.2 dengan renderer Skia (UI digambar sendiri, tanpa XML atau View bawaan Android)
- Entry point: `NativeActivity` lewat crate `android-activity` 0.6
- Jembatan ke Android: JNI (`jni` 0.21) untuk path aplikasi, folder native library, dan ganti orientasi
- Logging: `android_logger`
- Packaging: Gradle 8.5 + Java 17, dengan `useLegacyPackaging` supaya binary runtime bisa dieksekusi dari folder native lib

## Runtime kode

- `scripts/fetch-runtimes.sh` mengambil paket Node.js, Python, clang, lld, dan libc++ dari repo Termux saat build
- Binary disimpan sebagai `libnode.so`, `libpython3.so`, `libclang.so`, dan `liblld.so` di `jniLibs`, lalu dijalankan sebagai proses lewat `Command`
- Library tambahan, stdlib Python, resource clang, dan sysroot NDK dibundel di `assets`
- Tombol Run saat ini mendukung Node dan Python. Clang dan lld sudah dibundel tapi belum dipakai
- `scripts/termux-setup.sh` tersedia sebagai cadangan lewat `RUN_COMMAND` Termux

## Fitur UI

- Activity bar, panel Explorer, tab Welcome, halaman Start/Recent/Walkthroughs, status bar biru
- Tombol sembunyikan sidebar
- Tombol rotate portrait/landscape di title bar
- Tombol Run di tab bar

## Struktur proyek

- `src/lib.rs`: entry point `android_main`, hubungkan UI dengan Rust
- `src/runtime.rs`: menjalankan Node/Python
- `src/jni_helpers.rs`: helper JNI (path dan orientasi)
- `ui/app.slint`: seluruh tampilan
- `scripts/`: fetch runtime dan setup Termux
- `.github/workflows/build.yml`: pipeline build APK dan rilis otomatis

## Belum selesai

- Open Folder, Open File, Open Recent, dan New File belum disambungkan ke Rust
- Belum ada editor teks, syntax highlighting, file tree, dan terminal/output panel
- Path script Run masih hardcode ke `/data/local/tmp/nuxiacode-test`, output belum tampil di UI
- Release masih di-sign pakai debug key

## Build

Push ke GitHub, lalu ambil APK dari halaman Releases.
