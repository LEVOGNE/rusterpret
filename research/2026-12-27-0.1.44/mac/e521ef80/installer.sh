set -eu
d=$D
mkdir -p "$d/stub"
cat > "$d/stub/rustup" <<'STUB'
#!/bin/sh
printf 'rustup' >>"$STUB_LOG"
for argument; do printf ' <%s>' "$argument" >>"$STUB_LOG"; done
printf '\n' >>"$STUB_LOG"
STUB
cat > "$d/stub/curl" <<'STUB'
#!/bin/sh
echo unexpected-network-command >>"$STUB_LOG"
exit 79
STUB
chmod +x "$d/stub/rustup" "$d/stub/curl"
cd "$d/src"
/bin/sh -n install.sh
/usr/bin/xcode-select -p
for form in split equal; do
  export STUB_LOG="$d/raw/installer-$form.args"
  root="$d/inert-$form"
  if [ "$form" = split ]; then set -- --root "$root" --locked; else set -- "--root=$root"; fi
  PATH="$d/stub:/usr/bin:/bin" CARGO_HOME="$d/inert-cargo" /bin/sh ./install.sh "$@" >"$d/raw/installer-$form.log" 2>&1
  grep -F 'rustup <toolchain> <install> <nightly-2026-11-14> <--no-self-update> <--profile> <minimal> <--component> <rustc-dev> <--component> <llvm-tools> <--component> <rust-src>' "$STUB_LOG"
  case "$form" in
    split) expected="<--root> <$root> <--locked>" ;;
    equal) expected="<--root=$root>" ;;
  esac
  grep -Fx "rustup <run> <nightly-2026-11-14> <cargo> <install> <rusterpret@0.1.43> $expected" "$STUB_LOG"
  grep -F "command is in $root/bin" "$d/raw/installer-$form.log" >/dev/null
  test ! -e "$root"
  test "$(wc -l < "$STUB_LOG" | tr -d ' ')" = 2
  echo "$form exit=0"
done
