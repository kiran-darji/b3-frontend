# bbb-frontend

## Development

Requires [rustup](https://rustup.rs/) and [just](https://github.com/casey/just).
The toolchain is pinned in `rust-toolchain.toml` and installed automatically.
This is a client-side rendered [Leptos](https://leptos.dev/) site built with
[trunk](https://trunkrs.dev/) (`cargo install trunk --locked`).

```sh
just serve    # dev server with live reload on http://127.0.0.1:8080
just release  # optimised static site in dist/
just build  # compile
just test   # run tests
just lint   # clippy + format check
just fmt    # auto-format
just add X  # add a dependency (cargo add)
```

`dist/` is plain HTML, JS, wasm and CSS: deploy it to any static host.

## Layout

```
Cargo.toml        # package metadata + dependencies (like pyproject.toml)
Cargo.lock        # exact resolved versions (like uv.lock)
src/lib.rs        # library crate root: declare modules with `mod foo;`
src/main.rs       # wasm entry point, mounts App to <body>
index.html        # trunk entry point: links the wasm, CSS and assets
Trunk.toml        # trunk build/serve settings
style/main.css    # stylesheet (bundled by trunk)
public/           # static files copied to dist/public/ as-is
tests/            # integration tests (public API only)
```

Add a module: create `src/foo.rs`, then add `pub mod foo;` to `src/lib.rs`.
For a nested module use `src/foo/mod.rs` or `src/foo.rs` + `src/foo/bar.rs`.
