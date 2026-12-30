#!/bin/bash
# Keeps ~/.simpmusic/db as it is, beside it, before a server that is about to upgrade it. An older SimpMusic could not
# open it afterwards. run.sh --hot calls it, and hot reload again before each new server (src/hot/kotlin.rs).
set -euo pipefail
cd "$(dirname "$0")/.."

db="$HOME/.simpmusic/db"
if [ ! -f "$db/Music Database" ]; then exit 0; fi
next=$(sed -n 's/^ *version = \([0-9]*\),$/\1/p' core/data/src/commonMain/kotlin/com/maxrave/data/db/MusicDatabase.kt)
# SQLite keeps it at byte 60 of the file, the highest byte first.
now=$(od -An -tu1 -j60 -N4 "$db/Music Database" | awk 'NF { print (($1 * 256 + $2) * 256 + $3) * 256 + $4 }')
if [ "$now" -ge "$next" ]; then exit 0; fi
# Kept already, by a run before: what is in the file can be upgraded since, and SQLite still have it in the log beside it.
if [ -d "$db-version-$now" ]; then exit 0; fi
echo "Upgrading your database from version $now to $next. What it was is kept in $db-version-$now"
rm -rf "$db-version-$now.partial"
cp -R "$db" "$db-version-$now.partial"
mv "$db-version-$now.partial" "$db-version-$now"
