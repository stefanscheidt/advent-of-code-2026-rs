#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 <day>" >&2
  exit 1
fi

printf -v DAY "%02d" "$((10#$1))"
DEST="src/bin/${DAY}.rs"

if [[ -e "$DEST" ]]; then
  echo "$DEST already exists, skipping."
  exit 0
fi

sed 's/const DAY: &str = "NN";/const DAY: \&str = "'"$DAY"'";/' src/bin/NN.rs > "$DEST"
echo "Created $DEST"
