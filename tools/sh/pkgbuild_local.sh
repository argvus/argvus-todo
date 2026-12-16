#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/../.." && pwd)"

BUILD_DIR="$ROOT_DIR/build"
ARTIFACTS_DIR="$BUILD_DIR/artifacts"
DIST_DIR="$BUILD_DIR/dist"
CARGO_TARGET_CACHE="$BUILD_DIR/cargo-target"

PKGBUILD_DIR="$ROOT_DIR/packaging/archlinux/pkgbuilds/local"
PKGBUILD="$PKGBUILD_DIR/PKGBUILD"

read -r pkgname pkgver <<<"$(bash -c 'source "$1"; printf "%s %s" "$pkgname" "$pkgver"' bash "$PKGBUILD")"

build_dependencies="$(bash -c '
	source "$1"
	for dependency in "${makedepends[@]}" "${checkdepends[@]}"; do
		[[ -n "$dependency" ]] && printf "%s\n" "$dependency"
	done
' bash "$PKGBUILD")"
if [[ -n "$build_dependencies" ]]; then
	mapfile -t build_dependencies <<< "$build_dependencies"
	command -v pacman >/dev/null 2>&1 || {
		printf 'error: pacman is required to check build dependencies\n' >&2
		exit 1
	}
	if missing_dependencies="$(pacman -T "${build_dependencies[@]}")"; then
		:
	else
		pacman_status=$?
		if (( pacman_status == 127 )); then
			printf 'error: missing build/check dependencies for %s:\n%s\n' \
				"$pkgname" "$missing_dependencies" >&2
		else
			printf 'error: pacman could not check build dependencies for %s (exit %s)\n' \
				"$pkgname" "$pacman_status" >&2
		fi
		exit 1
	fi
fi

# The workspace reads shared crates from the argvus checkout beside it.
[[ -f "$ROOT_DIR/../argvus/Cargo.toml" ]] || {
	printf 'error: argvus checkout not found beside %s\n' "$ROOT_DIR" >&2
	exit 1
}

mkdir -p "$ARTIFACTS_DIR" "$DIST_DIR" "$CARGO_TARGET_CACHE"
find "$DIST_DIR" -maxdepth 1 -type f -name "${pkgname}-*.pkg.tar.*" -delete

archive="$ARTIFACTS_DIR/${pkgname}-${pkgver}.tar.gz"

echo "Creating local source archive: $archive"
tar -czf "$archive" \
  --exclude='./.git' \
  --exclude='./.release' \
  --exclude='./packages-repo' \
  --exclude='./build' \
  --exclude='./dist' \
  --exclude='./target' \
  --exclude='./tools' \
  --exclude='./argvus-src' \
  --exclude='./packaging/archlinux/pkgbuilds/local/src' \
  --exclude='./packaging/archlinux/pkgbuilds/local/pkg' \
  --exclude='./packaging/archlinux/pkgbuilds/local/PKGBUILD.local' \
  --exclude='./packaging/archlinux/pkgbuilds/local/*.pkg.tar*' \
  --exclude='./packaging/archlinux/pkgbuilds/local/*.tar.gz' \
  --exclude='./packaging/archlinux/pkgbuilds/remote/src' \
  --exclude='./packaging/archlinux/pkgbuilds/remote/pkg' \
  --transform "s#^\./#${pkgname}-${pkgver}/#" \
  -C "$ROOT_DIR" .

if [[ -n "${MAKEPKG_FLAGS:-}" ]]; then
  # shellcheck disable=SC2206
  flags=(${MAKEPKG_FLAGS})
else
  flags=(--nodeps --noconfirm --needed --cleanbuild --force --check)
fi

cd "$PKGBUILD_DIR"
export BUILDDIR="$ARTIFACTS_DIR"
export SRCDEST="$ARTIFACTS_DIR"
export PKGDEST="$DIST_DIR"

# Let Cargo track source changes in the checkout across package builds.
export ARGVUS_LOCAL_CARGO_ROOT="$ROOT_DIR"

{
  printf 'export CARGO_TARGET_DIR=%q\n' "$CARGO_TARGET_CACHE"
  cat "$PKGBUILD"
} > "$PKGBUILD_DIR/PKGBUILD.local"
trap 'rm -f "$PKGBUILD_DIR/PKGBUILD.local"' EXIT

sha256="$(sha256sum "$archive" | awk '{print $1}')"
sed -i "s/^sha256sums=.*/sha256sums=(\"${sha256}\")/" "$PKGBUILD_DIR/PKGBUILD.local"

makepkg -p PKGBUILD.local "${flags[@]}" "$@"

printf 'Packages created in %s:\n' "$DIST_DIR"
find "$DIST_DIR" -maxdepth 1 -type f -name "${pkgname}-*.pkg.tar.zst" -printf '  %f\n' | sort

printf 'Artifacts kept in %s:\n' "$ARTIFACTS_DIR"
find "$ARTIFACTS_DIR" -mindepth 1 -maxdepth 1 -printf '  %f\n' | sort
