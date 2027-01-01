#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET="${SKILLS_DIR:-$HOME/.gemini/config/skills}"
PROFILE="core"
CUSTOM_SKILLS=""
WITH_RUST=0
WITH_HOOK=0
USE_COPY=0
DO_UNINSTALL=0

ALL_SKILLS="skill-auditor skill-router systematic-debug surgical-patch tdd-ship sast-audit ml-eval-lab rag-llm-architect spec-plan-build quality-gate perf-profiler artifact-safety-re pr-evidence-review frontend-polish prose-de-slop docker-ci-hardener db-schema-guard research-cite-guard"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --profile) PROFILE="${2:-core}"; shift 2 ;;
    --skills) CUSTOM_SKILLS="${2:-}"; shift 2 ;;
    --target) TARGET="${2:-$TARGET}"; shift 2 ;;
    --with-rust) WITH_RUST=1; shift ;;
    --with-hook) WITH_HOOK=1; shift ;;
    --copy) USE_COPY=1; shift ;;
    --uninstall) DO_UNINSTALL=1; shift ;;
    -h|--help)
      cat <<'EOF'
Usage: bash install.sh [options]

Options:
  --profile <core|security|ml|ship|writer|all>  Select an 80/20 skill profile (default: core)
  --skills <a,b,c>                              Install explicit comma-separated skills
  --target <dir>                                Destination skills dir (default: ~/.gemini/config/skills)
  --copy                                        Copy directories instead of symlinking
  --with-rust                                   Build agyskill release binary into ~/.local/bin/
  --with-hook                                   Install cross-platform PreToolUse command guard hook
  --uninstall                                   Remove antigravity-skillkit skills from target dir
  -h, --help                                    Show help
EOF
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done

if [ "$DO_UNINSTALL" -eq 1 ]; then
  removed=0
  for s in $ALL_SKILLS; do
    if [ -e "$TARGET/$s" ] || [ -L "$TARGET/$s" ]; then
      rm -rf "$TARGET/$s"
      echo "  removed $TARGET/$s"
      removed=$((removed + 1))
    fi
  done
  echo "Uninstall complete ($removed removed)."
  exit 0
fi

if [ -n "$CUSTOM_SKILLS" ]; then
  SELECTED="$(echo "$CUSTOM_SKILLS" | tr ',' ' ')"
else
  case "$PROFILE" in
    core) SELECTED="skill-auditor skill-router systematic-debug surgical-patch tdd-ship quality-gate" ;;
    security) SELECTED="skill-auditor sast-audit artifact-safety-re docker-ci-hardener systematic-debug quality-gate" ;;
    ml) SELECTED="ml-eval-lab rag-llm-architect research-cite-guard skill-router perf-profiler quality-gate" ;;
    ship) SELECTED="spec-plan-build tdd-ship surgical-patch pr-evidence-review db-schema-guard quality-gate" ;;
    writer) SELECTED="prose-de-slop research-cite-guard frontend-polish pr-evidence-review quality-gate" ;;
    all) SELECTED="$ALL_SKILLS" ;;
    *) echo "Unknown profile: $PROFILE (use core|security|ml|ship|writer|all)" >&2; exit 1 ;;
  esac
fi

mkdir -p "$TARGET"
echo "==> Installing antigravity-skillkit v0.3.0 -> $TARGET"
count=0
for name in $SELECTED; do
  src="$ROOT/skills/$name"
  if [ ! -d "$src" ]; then
    echo "Unknown skill: $name" >&2
    exit 1
  fi
  rm -rf "$TARGET/$name"
  if [ "$USE_COPY" -eq 1 ]; then
    cp -R "$src" "$TARGET/$name"
    echo "  [copy] $name"
  else
    ln -sfn "$src" "$TARGET/$name"
    echo "  [link] $name"
  fi
  count=$((count + 1))
done

if [ "$WITH_HOOK" -eq 1 ]; then
  HROOT="$(dirname "$TARGET")"
  mkdir -p "$HROOT/scripts"
  cp "$ROOT/scripts/guard_hook.js" "$HROOT/scripts/guard_hook.js"
  if [ ! -f "$HROOT/hooks.json" ]; then
    cp "$ROOT/hooks.json" "$HROOT/hooks.json"
    echo "  [hook] installed $HROOT/hooks.json + scripts/guard_hook.js"
  else
    echo "  [hook] copied scripts/guard_hook.js (existing $HROOT/hooks.json preserved; merge manually)"
  fi
fi

if [ "$WITH_RUST" -eq 1 ]; then
  cargo build --release --locked --manifest-path "$ROOT/rust-cli/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  ln -sfn "$ROOT/rust-cli/target/release/agyskill" "$HOME/.local/bin/agyskill"
  echo "  [bin] linked $HOME/.local/bin/agyskill"
fi

echo ""
echo "Done ($count skills installed)."
echo "Tip: audit third-party skills with 'agyskill audit <path>' or bundle a plugin with 'agyskill bundle --profile $PROFILE --out dist/agy-$PROFILE-pack'."
