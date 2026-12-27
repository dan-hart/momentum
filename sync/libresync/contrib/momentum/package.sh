#!/bin/sh
# Write a minimal Docker build context to stdout. Never send the source or data directory.
set -eu
if [ "$#" -ne 1 ] || [ ! -x "$1" ] || [ -t 1 ]; then
    echo "usage: $0 /path/to/static-linux-daemon > backend.tar" >&2
    exit 2
fi
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -f "$work/Dockerfile" "$work/LICENSE" "$work/momentum-sync"; rmdir "$work"' EXIT
cp "$here/Dockerfile" "$here/../../LICENSE" "$work/"
cp "$1" "$work/momentum-sync"
chmod 755 "$work/momentum-sync"
chmod 644 "$work/LICENSE" "$work/Dockerfile"
COPYFILE_DISABLE=1 tar --format=ustar -cf - -C "$work" Dockerfile LICENSE momentum-sync
