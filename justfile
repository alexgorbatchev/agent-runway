set dotenv-load := false

default:
    @just --list

# Prepare development dependencies
setup:
    cargo fetch --locked

# Run the service and its dashboard, using a history of its own inside the checkout
run *args:
    cargo run --locked -- service run --state-dir .state/dev {{ args }}

# Run the CLI in human mode
cli *args:
    cargo run --locked -- {{ args }}

# Run the CLI in agent mode
cli-ai *args:
    AGENT=1 cargo run --locked -- {{ args }}

# Run the test suite
test:
    cargo test --locked

# Run tests when a file they depend on changed since the merge base
test-affected base="origin/main":
    #!/usr/bin/env bash
    set -euo pipefail
    candidate={{ quote(base) }}
    if git rev-parse --verify --quiet --end-of-options "$candidate^{commit}" >/dev/null; then
        base=$(git merge-base -- "$candidate" HEAD)
        files=$(git diff --name-only "$base" --; git ls-files --others --exclude-standard)
        if ! grep -qvE '^(README\.md|AGENTS\.md|LICENSE|\.gitignore|\.cleanup|docs/.*|scripts/.*|)$' <<<"$files"; then
            echo 'No agent-runway test inputs changed.'
            exit 0
        fi
    fi
    echo 'Selected agent-runway: package or test inputs changed.'
    just test

# Run the tests with line and function coverage gates
coverage:
    cargo llvm-cov --locked --ignore-filename-regex '(^|/)tests/' --fail-under-lines 90 --fail-under-functions 90

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --all-targets --locked -- -D warnings

# Validate without modifying files
check: fmt-check lint coverage

# Build the release binary into bin/
build:
    cargo build --release --locked
    mkdir -p bin
    rm -f bin/agent-runway
    cp target/release/agent-runway bin/

# Retake the README screenshots from made-up data
screenshots out="docs/screenshots":
    cargo build --locked
    scripts/screenshots {{ quote(out) }}

# Remove ignored, reinstallable outputs and expired scratch files
clean:
    #!/bin/sh
    set -eu
    git config --no-includes --file .cleanup --list >/dev/null
    targets=$(git config --no-includes --file .cleanup --get-all clean.path) || test "$?" -eq 1
    printf '%s\n' "$targets" | while IFS= read -r target; do
        case "$target" in
            '') continue ;;
            /*|../*|*/../*|*/..|..|.|./*|*/./*) exit 1 ;;
            */) [ -d "$target" ] && [ ! -L "${target%/}" ] || continue ;;
            *) [ -f "$target" ] && [ ! -L "$target" ] || continue ;;
        esac
        git --literal-pathspecs clean -fdX -- "$target"
    done
    if [ -d .tmp ] && [ ! -L .tmp ] && git check-ignore -q -- .tmp/; then
        find .tmp -xdev -mindepth 1 -maxdepth 1 -type f -mtime +0 -ctime +0 \
            -exec git --literal-pathspecs clean -fX -- {} +
    fi
