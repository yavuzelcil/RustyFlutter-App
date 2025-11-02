# Flutter Build Script for Xcode
set -e
set -x

if [ -z "$FLUTTER_ROOT" ]; then
  echo "FLUTTER_ROOT must be set"
  exit 1
fi

"$FLUTTER_ROOT/packages/flutter_tools/bin/xcode_backend.sh" build
"$FLUTTER_ROOT/packages/flutter_tools/bin/xcode_backend.sh" embed_and_thin
