#!/bin/sh
# The version the packages carry: the app's own without what follows its numbers, as 2.9.0-hf is 2.9.0 to the systems.
sed -n 's/^version-name *= *"\([0-9.]*\).*/\1/p' "$(dirname "$0")/../../gradle/libs.versions.toml"
