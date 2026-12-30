#!/usr/bin/env bash
# Optional export from a source snapshot; never replace an existing destination file.
set -euo pipefail
if [[ $# != 1 ]]; then
    echo "Usage: bash scripts/setup-reference-assets.sh DESTINATION_DIRECTORY" >&2
    exit 2
fi
source_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/../assets/reference" && pwd)"
files=(scene.obj orientation.png README.md LICENSE SHA256SUMS)
(cd "$source_dir" && sha256sum --check SHA256SUMS)
mkdir -p -- "$1"
destination="$(cd -- "$1" && pwd)"
for name in "${files[@]}"; do
    if [[ -e "$destination/$name" || -L "$destination/$name" ]]; then
        echo "Refusing to overwrite $destination/$name; choose an empty directory or remove the conflicting file yourself." >&2
        exit 1
    fi
done
# Exclusive writes also protect files created between the preflight and copy.
set -o noclobber
for name in "${files[@]}"; do
    cat -- "$source_dir/$name" > "$destination/$name"
done
(cd "$destination" && sha256sum --check SHA256SUMS)
