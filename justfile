# --- just conventions ---------------------------------------------------------------
# - One runner per repo: no Makefile; scripts stay in package.json/Cargo.toml; CI calls `just`, never the tool underneath.
# - Same recipe names everywhere; add a recipe instead of typing the raw tool.
# - Stages exist where the project has them; a missing stage is exempt, lint and format never.
# - `install` is the only `sudo` recipe. Optional: dev, run, package, clean, update, release.
# - check mirrors CI, lockfiles included (`cargo test --locked`, `bun install --frozen-lockfile`); jobs may narrow it to `just lint` / `just test`.
# - Forwarding recipes are one body line, never the script body; cross-directory work lives here, not in a `package.json` script that `cd`s away.
# - Recipes hold only unguessable knowledge: flags, ordering, env vars, install prefixes, tool versions; not a `cargo build` alias.
# - POSIX `sh` unless fish is needed; no secrets, no network in `check`, no system mutation outside `install`.
# - No recipe installs or downloads tools: call them from PATH; CI pins and installs them.
# - CI jobs that lack a tool narrow `check`, never add an install step to a recipe.
# - Hooks pass file lists to `*-staged` and argument recipes.
# - Edit this header in `~/Projects/.scaffold/template/justfile.jinja` first, then the repos.
# --- end just conventions -----------------------------------------------------------

import? 'format.just'

#----------------------------------------------------------------------
# Verify the repo: lint, format check, conventions, tests and workflow lint.
default: check

#----------------------------------------------------------------------
# Release build.
build:
    cargo build --release --locked

#----------------------------------------------------------------------
# Print the changelog for a tag (`just changelog v1.2.3`).
changelog at:
    cog changelog --at {{ at }}

#----------------------------------------------------------------------
# Everything CI checks, plus workflow lint.
check: check-release workflows

#----------------------------------------------------------------------
# Lint, format check, convention header and tests.
check-release: lint format-check conventions test

#----------------------------------------------------------------------
# Remove build artifacts.
clean:
    cargo clean

#----------------------------------------------------------------------
# Verify commit messages in a range (`just commits origin/main..HEAD`).
commits range="origin/main..HEAD":
    cog check {{ range }}

#----------------------------------------------------------------------
# Fail if the conventions header, recipe order or dividers differ.
conventions:
    #!/bin/sh
    set -eu
    grep -q '^# --- just conventions' justfile
    grep -q '^# --- end just conventions' justfile
    just --fmt --check
    awk '/^[a-z][a-z0-9-]*( |:)/ { sub(/[ :].*/, ""); if ($0 != "default") print }' justfile | LC_ALL=C sort -c || {
        echo "justfile recipes are not sorted" >&2
        exit 1
    }
    [ "$(grep -c '^#----------------------------------------------------------------------$' justfile)" -eq "$(awk '/^[a-z][a-z0-9-]*( |:)/ { sub(/[ :].*/, ""); print }' justfile | wc -l)" ] || {
        echo "every recipe needs one divider" >&2
        exit 1
    }

#----------------------------------------------------------------------
# Report which tools the recipes need are missing.
doctor:
    #!/bin/sh
    set -u
    missing=0
    for tool in git cog actionlint zizmor cargo rustc typos shfmt taplo yamlfmt; do
        if command -v "$tool" >/dev/null 2>&1; then
            printf 'ok      %s\n' "$tool"
        else
            printf 'MISSING %s\n' "$tool"
            missing=1
        fi
    done
    exit "$missing"

#----------------------------------------------------------------------
# Rewrite formatting.
format: format-config
    cargo fmt --all

#----------------------------------------------------------------------
# Fail if anything needs formatting.
format-check: format-config-check
    cargo fmt --all -- --check

#----------------------------------------------------------------------
# Create Cargo.lock.
init:
    cargo fetch

#----------------------------------------------------------------------
# Fixed /usr prefix: packaging/colorpickle.desktop pins Exec=/usr/bin/colorpickle, which the KWin D-Bus allowlist matches against.
install: build
    sudo install -Dm755 target/release/colorpickle /usr/bin/colorpickle
    sudo install -Dm644 packaging/colorpickle.desktop /usr/share/applications/colorpickle.desktop
    sudo install -Dm644 assets/colorpickle.svg /usr/share/icons/hicolor/scalable/apps/colorpickle.svg
    sudo install -Dm644 assets/colorpickle.png /usr/share/icons/hicolor/256x256/apps/colorpickle.png
    sudo update-desktop-database /usr/share/applications

#----------------------------------------------------------------------
# Clippy, warnings as errors.
lint:
    typos .
    cargo clippy --locked --workspace --all-targets -- -D warnings

#----------------------------------------------------------------------
# typos over a file list, as the pre-commit hook passes it (--force-exclude keeps the _typos.toml exclusions).
lint-typos-staged *files:
    typos --force-exclude {{ files }}

#----------------------------------------------------------------------
# Preview dependency updates above the semver ranges.
outdated:
    cargo outdated -w

#----------------------------------------------------------------------
# .deb, .rpm, AppImage and tarball into target/.
package:
    packaging/build.sh

#----------------------------------------------------------------------
# Bump, commit, tag and push the version from conventional commits.
release:
    cog bump --auto

#----------------------------------------------------------------------
# Debug build and run.
run:
    cargo run

#----------------------------------------------------------------------
# Test suite.
test:
    cargo test --locked --workspace

#----------------------------------------------------------------------
# Refresh dependencies to the latest allowed versions.
update:
    cargo upgrade && cargo update --verbose

#----------------------------------------------------------------------
# Lint workflows with actionlint and zizmor (auditor persona).
workflows:
    actionlint
    zizmor --offline --persona=auditor .github/workflows
