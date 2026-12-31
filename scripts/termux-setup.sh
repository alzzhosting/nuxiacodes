#!/data/data/com.termux/files/usr/bin/bash
# Jalankan di Termux kalau ingin fallback RUN_COMMAND
mkdir -p ~/.termux
grep -q allow-external-apps ~/.termux/termux.properties 2>/dev/null \
  || echo 'allow-external-apps=true' >> ~/.termux/termux.properties
termux-reload-settings
pkg update -y
pkg install -y nodejs python git clang
echo "Termux ready. Grant 'Run commands in Termux' permission to NuxiaCode."
