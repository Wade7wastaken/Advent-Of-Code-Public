#!/usr/bin/env bash

set -euo pipefail

# Require day_number; year_number defaults to 26
if [[ $# -lt 1 || $# -gt 2 ]]; then
    echo "Usage: $0 <day_number> [year_number]" >&2
    exit 1
fi

day_number="$1"
year_number="${2:-26}"

# Validate integer arguments
if [[ ! "$day_number" =~ ^[0-9]+$ || ! "$year_number" =~ ^[0-9]+$ ]]; then
    echo "Error: day_number and year_number must be integers." >&2
    exit 1
fi

# Normalize numbers and pad day_number to 2 digits
day_number=$((10#$day_number))
year_number=$((10#$year_number))
day_number_padded=$(printf "%02d" "$day_number")

# Set paths
template_path="./template"
destination_path="a20${year_number}/src/bin/${year_number}day${day_number_padded}/"

# Create destination directory
mkdir -p "$destination_path"

# Copy template files
cp -R -f "${template_path}/." "$destination_path"