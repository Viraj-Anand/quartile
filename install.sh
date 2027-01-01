#!/bin/sh
# Installs Quartile on Linux and macOS:
#   curl -fsSL https://raw.githubusercontent.com/yigit-art/quartile/main/install.sh | sh
# QUARTILE_HOME changes the folder, QUARTILE_VERSION picks a version such as v0.2.0.
set -eu

main() {
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
        Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-gnu ;;
        Darwin-x86_64) target=x86_64-apple-darwin ;;
        Darwin-arm64) target=aarch64-apple-darwin ;;
        *)
            echo "There is no ready-made Quartile for $(uname -s) on $(uname -m)." >&2
            echo "With Rust installed: cargo install --git https://github.com/yigit-art/quartile" >&2
            exit 1
            ;;
    esac
    releases=https://github.com/yigit-art/quartile/releases
    if [ -n "${QUARTILE_VERSION:-}" ]; then
        from="$releases/download/$QUARTILE_VERSION"
    else
        from="$releases/latest/download"
    fi
    file="quartile-$target.tar.gz"
    bin="${QUARTILE_HOME:-$HOME/.quartile}/bin"

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading $from/$file"
    curl -fsSL "$from/$file" -o "$tmp/$file"
    curl -fsSL "$from/$file.sha256" -o "$tmp/$file.sha256"
    cd "$tmp"
    if command -v sha256sum >/dev/null; then
        sha256sum -c "$file.sha256" >/dev/null
    else
        shasum -a 256 -c "$file.sha256" >/dev/null
    fi
    tar -xzf "$file"
    mkdir -p "$bin"
    # Moving, unlike copying, also works while an older version is running.
    mv -f quartile "$bin/quartile"
    echo "Installed $("$bin/quartile" version) in $bin"

    case ":$PATH:" in
        *":$bin:"*) ;;
        *)
            echo
            echo "To use it in every terminal, add this line to your shell's start-up file:"
            echo "  export PATH=\"$bin:\$PATH\""
            ;;
    esac
    echo
    echo "Try it:  quartile new hello && cd hello && quartile run main.qtl"
}

# Everything is in a function, so that half a download does nothing.
main
