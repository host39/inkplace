#!/usr/bin/env bash
# Only skip checks for positively identified paths. Include both sides of renames.
set -eu

classify() (
  case "$1" in
    push|pull_request) ;;
    *) return 1 ;;
  esac
  [[ "$2" =~ ^[0-9a-f]{40}$ ]] || return 1
  git merge-base --is-ancestor "$2" HEAD 2>/dev/null || return 1

  paths=$(mktemp) || return 1
  trap 'rm -f -- "$paths"' EXIT
  git diff --no-renames --name-only -z "$2" HEAD -- > "$paths" || return 1
  [[ -s "$paths" ]] || return 1
  rust=false web=false markdown=false image=false
  while IFS= read -r -d '' path; do
    case "$path" in
      *.md) markdown=true ;;
      # The workflow of the apps builds them. Here only their TypeScript is checked.
      apps/apk/*|apps/dap/*|packages/native/*) web=true ;;
      apps/api/Dockerfile|.dockerignore|apps/api/src/bin/*|packages/database/migrations/*|packages/database/build.rs|\
      Cargo.lock|Cargo.toml|rust-toolchain.toml|.cargo/*|apps/api/Cargo.toml|packages/*/Cargo.toml)
        rust=true image=true
        case "$path" in
          Cargo.lock|Cargo.toml|rust-toolchain.toml|.cargo/*|packages/contracts/*|packages/vault/*) web=true ;;
        esac ;;
      apps/web/*|scripts/build-wasm.sh) web=true ;;
      apps/api/browser-editor/*) rust=true web=true ;;
      apps/api/*|packages/assistant/*|packages/cloud/*|packages/core/*|packages/database/*|packages/editor/*|packages/logger/*|\
      packages/middleware/*|packages/security/*|packages/storage/*|packages/text/*)
        rust=true ;;
      rustfmt.toml) rust=true ;;
      packages/contracts/*|packages/vault/*) rust=true web=true ;;
      *) return 1 ;;
    esac
  done < "$paths"
  printf 'rust=%s\nweb=%s\nmarkdown=%s\nimage=%s\n' "$rust" "$web" "$markdown" "$image"
)

classify "${1-}" "${2-}" || printf 'rust=true\nweb=true\nmarkdown=true\nimage=true\n'
