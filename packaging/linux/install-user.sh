#!/usr/bin/env bash
# Installs MATSU Editor's desktop file for the current user, from the folder of an unpacked tar.gz.
# With --with-mime it also installs the file types (the XML next to this script). It writes only
# below $XDG_DATA_HOME (~/.local/share) and never needs administrator rights.
#
#   ./install-user.sh [--with-mime]
#
# The desktop file of the package says `Exec=matsu %F`; here it gets the absolute path of the `matsu`
# next to this script, written as the Desktop Entry Specification asks for a path that may hold
# spaces: in double quotes, with `"`, backtick, `$` and `\` escaped by a backslash (and each backslash
# doubled again, because the value is a string of a key file: `$` becomes two backslashes and `$`, `\`
# becomes four backslashes), and a literal `%` written `%%`.
# (https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html)
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
id=io.github.stofu5678.matsu-editor
data=${XDG_DATA_HOME:-$HOME/.local/share}

if [ ! -x "$here/matsu" ]; then
  echo "install-user.sh: $here/matsu is not here; run this script from the unpacked folder." >&2
  exit 1
fi

# The path is passed to awk through the environment, which awk does not interpret (unlike -v).
exe=$(printf '%s' "$here/matsu" | sed -e 's/%/%%/g' -e 's/\\/\\\\\\\\/g' -e 's/["`$]/\\\\&/g')
mkdir -p "$data/applications"
tmp=$(mktemp "$data/applications/.matsu-desktop.XXXXXX")
trap 'rm -f "$tmp"' EXIT
EXE=$exe awk '/^Exec=/ { print "Exec=\"" ENVIRON["EXE"] "\" %F"; next } { print }' \
  "$here/$id.desktop" > "$tmp"
chmod 644 "$tmp"
mv "$tmp" "$data/applications/$id.desktop"
echo "Installed $data/applications/$id.desktop"
# mimeinfo.cache of the folder is what lists the types an application opens (the "Open with" menus and
# the lookup of a default read it).
if command -v update-desktop-database >/dev/null; then
  update-desktop-database "$data/applications"
else
  echo "update-desktop-database is not installed: mimeinfo.cache in $data/applications is not updated," >&2
  echo "so MATSU Editor may not show in the 'Open with' menus until it is (desktop-file-utils)." >&2
fi

if [ "${1:-}" = --with-mime ]; then
  mkdir -p "$data/mime/packages"
  cp "$here/$id.xml" "$data/mime/packages/$id.xml"
  if command -v update-mime-database >/dev/null; then
    update-mime-database "$data/mime"
    echo "Installed the file types in $data/mime"
  else
    echo "update-mime-database is not installed: the file types are copied but not active yet." >&2
  fi
fi
