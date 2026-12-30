set -eu

formula=$1
version=$2
assets=$3

checksum() {
  value=$(cut -d' ' -f1 "$assets/qrsmith-$1.tar.gz.sha256")
  if ! printf '%s\n' "$value" | grep -Eqx '[0-9a-f]{64}'; then
    echo "invalid sha256 for $1" >&2
    return 1
  fi
  printf '%s' "$value"
}

arm=$(checksum aarch64-apple-darwin)
intel=$(checksum x86_64-apple-darwin)

awk -v version="$version" -v arm="$arm" -v intel="$intel" '
  /^  version "/ { sub(/".*"/, "\"" version "\"") }
  /on_arm do/ { sha = arm }
  /on_intel do/ { sha = intel }
  sha != "" && /sha256 "/ { sub(/".*"/, "\"" sha "\""); sha = "" }
  { print }
' "$formula" > "$formula.tmp"
mv "$formula.tmp" "$formula"
