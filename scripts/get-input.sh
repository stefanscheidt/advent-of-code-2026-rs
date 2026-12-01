#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "Usage: $0 <day> [year]" >&2
  exit 1
fi

if [[ -z "${AOC_SESSION:-}" ]]; then
  echo "Error: AOC_SESSION environment variable is not set." >&2
  exit 1
fi

DAY=$((10#$1))
YEAR=${2:-2026}

printf -v FILE "input/%02d.txt" "$DAY"

mkdir -p input
curl --fail --silent --show-error \
  "https://adventofcode.com/${YEAR}/day/${DAY}/input" \
  --cookie "session=${AOC_SESSION}" \
  -o "$FILE"

echo "Downloaded $FILE"
