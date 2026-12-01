#!/bin/sh
# Deploy the web app with a build stamp, so a browser can never run a stale bundle.
set -eu
cd "$(dirname "$0")"

STAMP=$(cat app.js style.css wasm/panhandler.js wasm/panhandler_bg.wasm | shasum -a 256 | cut -c1-10)

stamp() { sed -i '' "s|?v=[A-Za-z0-9]*|?v=$STAMP|g" "$1"; }
unstamp() { sed -i '' "s|?v=$STAMP|?v=BUILD|g" "$1"; }

# A missing id throws inside wire() and blanks the page; catch it before uploading.
python3 - <<'CHECK'
import re, sys
js = open('app.js').read()
html = open('index.html').read()
ids = set(re.findall(r"\$\('([^']+)'\)", js))
missing = [i for i in sorted(ids) if f'id="{i}"' not in html]
if missing:
    sys.exit("missing ids in index.html: " + ", ".join(missing))
CHECK

stamp index.html
stamp app.js

echo "build $STAMP"
echo "  html:  $(grep -o 'app\.js?v=[A-Za-z0-9]*' index.html)"
echo "  glue:  $(grep -o 'panhandler\.js?v=[A-Za-z0-9]*' app.js)"
echo "  wasm:  $(grep -o 'panhandler_bg\.wasm?v=[A-Za-z0-9]*' app.js)"

npx wrangler pages deploy . --project-name panhandler --branch main

unstamp index.html
unstamp app.js
echo "restored templates to ?v=BUILD"
