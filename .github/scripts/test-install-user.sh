#!/usr/bin/env bash
# Checks packaging/linux/install-user.sh (the tar.gz): the desktop file gets the absolute path of the program,
# quoted and escaped as the Desktop Entry Specification asks, also for a folder with spaces and with " ` $ \ and %.
# Runs in temporary folders only (XDG_DATA_HOME is one of them). For .github/workflows/package.yml.
set -euo pipefail

packaging="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/packaging/linux"
id=io.github.stofu5678.matsu-editor
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail() { echo "::error::$*"; exit 1; }

dir="$tmp/My Apps/we\$ird\"q\`b\\s%p"
mkdir -p "$dir" "$tmp/data"
cp "$packaging/install-user.sh" "$packaging/$id.desktop" "$packaging/$id.xml" "$dir/"
printf '#!/bin/sh\n' > "$dir/matsu"
chmod +x "$dir/matsu"

XDG_DATA_HOME="$tmp/data" bash "$dir/install-user.sh"
desktop="$tmp/data/applications/$id.desktop"
test -f "$desktop" || fail "the desktop file was not installed"

# Read the Exec line back as a launcher does: first the string of the key file (\\ is \), then the quoted argument
# of the Exec value (a backslash escapes the next character), and %% is %.
python3 -I - "$desktop" "$dir/matsu" <<'EOF'
import sys

text = open(sys.argv[1], encoding="utf-8").read()
want = sys.argv[2]
line = [l for l in text.splitlines() if l.startswith("Exec=")][0][len("Exec="):]


def key_file_string(value):
    out, i = "", 0
    while i < len(value):
        if value[i] == "\\":
            out += {"s": " ", "n": "\n", "t": "\t", "r": "\r", "\\": "\\"}[value[i + 1]]
            i += 2
        else:
            out += value[i]
            i += 1
    return out


value = key_file_string(line)
assert value.startswith('"'), value
i, arg = 1, ""
while value[i] != '"':
    if value[i] == "\\":
        arg += value[i + 1]
        i += 2
    else:
        arg += value[i]
        i += 1
rest = value[i + 1:]
assert arg.replace("%%", "%") == want, (arg, want)
assert rest == " %F", rest
print("the Exec line reads back as", want)
EOF

# update-desktop-database lists the application in mimeinfo.cache of the folder (when the program is there).
if command -v update-desktop-database >/dev/null; then
  grep -q "^text/plain=.*$id.desktop;" "$tmp/data/applications/mimeinfo.cache" || fail "mimeinfo.cache does not list MATSU"
fi

# Everything else of the file is the one of the package.
diff <(grep -v '^Exec=' "$packaging/$id.desktop") <(grep -v '^Exec=' "$desktop") || fail "the desktop file changed elsewhere"

# --with-mime copies the XML (and runs update-mime-database when it is there).
XDG_DATA_HOME="$tmp/data" bash "$dir/install-user.sh" --with-mime
test -f "$tmp/data/mime/packages/$id.xml" || fail "the XML was not installed"
echo "install-user.sh is fine"
