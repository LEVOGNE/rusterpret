#!/bin/bash
set -eu
base=$(cd "$(dirname "$0")/../.." && pwd -P)
mock="$base/installer-mock"
mkdir -p "$mock"/{tools,home,cargo}
export MOCK_CALLS="$base/raw/A/installer-mock-calls.txt"
: > "$MOCK_CALLS"
cat > "$mock/tools/rustup" <<'STUB'
#!/bin/sh
printf '<%s>\n' "$@" >> "$MOCK_CALLS"
exit 0
STUB
cat > "$mock/tools/xcode-select" <<'STUB'
#!/bin/sh
test "$#" -eq 1 && test "$1" = -p
STUB
cat > "$mock/tools/curl" <<'STUB'
#!/bin/sh
printf 'unexpected curl\n' >> "$MOCK_CALLS"
exit 99
STUB
chmod +x "$mock/tools/"*
/bin/sh -n "$base/candidate/install.sh"
for switch in separate equals; do
  if [ "$switch" = separate ]; then
    set -- --root "$mock/root" --locked
  else
    set -- "--root=$mock/root"
  fi
  env -i HOME="$mock/home" CARGO_HOME="$mock/cargo" PATH="$mock/tools:/usr/bin:/bin" MOCK_CALLS="$MOCK_CALLS" \
      /bin/sh "$base/candidate/install.sh" "$@" > "$base/raw/A/installer-$switch.log" 2>&1
  grep -F "$mock/root/bin" "$base/raw/A/installer-$switch.log"
  test ! -e "$mock/root"
done
test "$(grep -c '^<--no-self-update>$' "$MOCK_CALLS")" -eq 2
test "$(grep -c '^<rusterpret@0.1.43>$' "$MOCK_CALLS")" -eq 2
test "$(grep -c '^<nightly-2026-11-14>$' "$MOCK_CALLS")" -eq 4
printf 'sh -n and both inert runs exit=0\n' > "$base/raw/A/installer-status.txt"
