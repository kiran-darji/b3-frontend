# List available commands
default:
    @just --list

# Serve the site with live reload on http://127.0.0.1:8080
serve:
    trunk serve

# Build the optimised static site into dist/
release:
    trunk build --release

# Download the live Analytics snapshot to content/stats.json (ignored by
# git), so `just serve` shows real numbers instead of the sample
stats:
    git fetch origin stats
    git show FETCH_HEAD:stats.json > content/stats.json

# Compile (debug, native + wasm)
build:
    cargo build --all-targets
    cargo build --target wasm32-unknown-unknown

# Type-check without producing binaries (fast)
check:
    cargo check --all-targets
    cargo check --target wasm32-unknown-unknown

# Lint and check formatting (leptosfmt checks view! macros, which cargo fmt skips)
lint:
    cargo fmt --check
    leptosfmt --check --quiet src
    cargo clippy --all-targets -- -D warnings
    cargo clippy --target wasm32-unknown-unknown -- -D warnings

# Auto-format (view! macros with leptosfmt, then everything with cargo fmt)
# and fix lint issues
fmt:
    leptosfmt --quiet src
    cargo fmt
    cargo clippy --all-targets --fix --allow-dirty --allow-staged

# Run tests (natively; component logic should live in plain functions)
test *args:
    cargo test {{args}}

# Build and open API docs
doc:
    cargo doc --no-deps --open

# Add a dependency, e.g. `just add serde --features derive`
add *args:
    cargo add {{args}}

# Remove build artifacts
clean:
    cargo clean
    rm -rf dist
