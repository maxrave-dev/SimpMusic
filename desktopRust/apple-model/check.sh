#!/usr/bin/env bash
# Has the conversations of AppleModel.swift held with a model that follows a script (check.swift), in the framework's own
# sessions: apple-model/check.sh, on macOS 27 or later. It needs no Apple Intelligence.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
sed -e 's/= SystemLanguageModel(guardrails: .permissiveContentTransformations)/= ScriptedModel()/' \
  -e 's/let state = AppleModelState.current/let state = AppleModelState.available/' \
  "$here/../../iosApp/SimpMusic/AppleModel.swift" > "$work/AppleModel.swift"
grep -q 'ScriptedModel()' "$work/AppleModel.swift" && grep -q 'let state = AppleModelState.available' "$work/AppleModel.swift" ||
  { echo 'AppleModel.swift has changed: check.sh finds no place for the script' >&2; exit 1; }
xcrun --sdk macosx swiftc -parse-as-library -swift-version 6 -suppress-warnings -target arm64-apple-macos27.0 \
  -o "$work/check" "$here/check.swift" "$work/AppleModel.swift"
"$work/check"
