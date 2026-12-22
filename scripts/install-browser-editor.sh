#!/usr/bin/env bash
# Installs the editor for encrypted documents (docs/adr/010-browser-editor.md) into the folder that
# BROWSER_EDITOR_DIR names:
#
#   bash scripts/install-browser-editor.sh /srv/inkspace/browser-editor
#
# It is CryptPad's build of Euro-Office, which descends from ONLYOFFICE: AGPL-3.0, a program of its
# own beside Inkspace. The version is the one in `BrowserEditorConfig` (apps/api).
set -euo pipefail

VERSION=9.3.2.3
RELEASE=v9.3.2%2B3
EDITOR=https://github.com/cryptpad/onlyoffice-editor/releases/download/$RELEASE/onlyoffice-editor.zip
EDITOR_SHA512=181978176e443b9ff9cce127e6aa9668a4ee8e81473cb0c0c4cf0d83dea9b6636c730d40e704ebe8fdf313498a3106bafe5c4021ae937b269d05a07b7be6bbb4
CONVERTER=https://github.com/cryptpad/onlyoffice-x2t-wasm/releases/download/$RELEASE/x2t.zip
CONVERTER_SHA512=ed0579097a0269877d6622b28b1e2718e1f9f4e8ac99301f5f13f5f052b3db24db789deab8c654044db588be103c139be74f83a0ca066dee1789522241c1af6e

folder=${1:?Usage: install-browser-editor.sh <folder>}
if [ -e "$folder/$VERSION" ]; then
  echo "Version $VERSION is already in $folder."
  exit
fi
mkdir -p "$folder"
work=$(mktemp -d "$folder/.install-XXXXXX")
trap 'rm -rf -- "$work"' EXIT

fetch() {
  curl --fail --location --proto '=https' --silent --show-error --output "$work/$1.zip" "$2"
  echo "$3  $work/$1.zip" | sha512sum --check --quiet
  mkdir -p "$work/new/$1"
  unzip -q "$work/$1.zip" -d "$work/new/$1"
}

echo "Downloading about 600 MB."
fetch office "$EDITOR" "$EDITOR_SHA512"
fetch x2t "$CONVERTER" "$CONVERTER_SHA512"

# Help pages, spelling dictionaries, source maps and editors that Inkspace never opens.
cd "$work/new/office"
rm -rf dictionaries sdkjs/visio web-apps/apps/*/embed web-apps/apps/documenteditor/forms \
  web-apps/apps/*/main/ie web-apps/apps/*/main/resources/help
find . -name '*.map' -delete

# Documents name fonts of Microsoft. These have the same widths, so lines and pages break where
# they do in Microsoft Office.
fonts=sdkjs/common/AllFonts.js
alias_font() {
  local row
  row=$(grep -m 1 -F "[\"$1\"," "$fonts")
  row=${row%$'\r'}
  ROW=$row NAME=$2 REAL=$1 awk '
    { print }
    index($0, "[\"" ENVIRON["REAL"] "\",") == 1 && !done {
      line = ENVIRON["ROW"]
      sub(/^\["[^"]*"/, "[\"" ENVIRON["NAME"] "\"", line)
      sub(/,?$/, ",", line)
      print line
      done = 1
    }' "$fonts" > "$fonts.new"
  mv "$fonts.new" "$fonts"
}
alias_font Tinos "Times New Roman"
alias_font Cousine "Courier New"
alias_font Caladea Cambria
rm -f "$fonts.br"

cat > ../NOTICE.txt <<NOTICE
The editor in "office" and the converter in "x2t" are Euro-Office and ONLYOFFICE, built by CryptPad.
License: GNU Affero General Public License, version 3 (https://www.gnu.org/licenses/agpl-3.0.html).

Source code
  https://github.com/cryptpad/onlyoffice-editor/tree/$RELEASE
  https://github.com/cryptpad/onlyoffice-x2t-wasm/tree/$RELEASE

Changes by Inkspace (scripts/install-browser-editor.sh)
  Help pages, dictionaries, source maps, the diagram, form and embedded editors are left out.
  The fonts Tinos, Cousine and Caladea also answer to the names of the Microsoft fonts that they
  have the measures of.
NOTICE

cd - > /dev/null
mv "$work/new" "$folder/$VERSION"
echo "Installed version $VERSION in $folder."
