# b3-frontend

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
Cargo.toml              # package metadata + dependencies
index.html              # trunk entry point: links the wasm, CSS and assets
Trunk.toml              # trunk build/serve settings
style/main.css          # stylesheet (bundled by trunk)
public/                 # static files copied to dist/public/ as-is
src/main.rs             # wasm entry point, mounts App to <body>
src/lib.rs              # module list
src/site.rs             # site content: name, nav links, profile, bio, links
src/app.rs              # root component: router, page shell, routes
src/components/         # pieces shared across pages (banner, profile)
src/pages/              # one module per route (home, not found)
```

To change what the site says (name, bio, links), edit `src/site.rs`.

To add a page: create `src/pages/<name>.rs` and declare it in
`src/pages/mod.rs`, add a `Link` to `NAV_LINKS` in `src/site.rs`, and add a
matching `<Route>` in `src/app.rs`.

## Deployment

The site deploys to GitHub Pages on the custom domain
<https://kiran-darji-b3-blog.com/> via `.github/workflows/deploy.yml`.
Only the `release` branch deploys: pushing to `main` (the dev branch) never
does, and the `github-pages` environment only accepts deployments from `release`.

To deploy the current `main`:

```sh
git push origin main:release   # fast-forwards release to main and triggers the deploy
gh run watch                   # follow the deploy run
```

To redeploy without new commits, run the workflow from the Actions tab
(or `gh workflow run deploy.yml --ref release`).

The workflow builds with `trunk build --release --public-url /` because the
site is served from the root of its own domain. `dist/index.html` is also
copied to `404.html` so unknown paths load the app. To preview the production
build locally, run `just release` and serve `dist/`.

### Custom domain

`CNAME` records the domain. With an Actions-based Pages deploy, GitHub ignores
a `CNAME` file in the build output, so the domain is set in repo settings
instead. One-time setup:

1. **Verify the domain** (prevents takeover): GitHub → Settings → Pages →
   *Add a domain*, then add the TXT record it shows at your DNS provider.
2. **DNS records** at your registrar:

   | Type | Name | Value |
   |------|------|-------|
   | A    | `@`   | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` |
   | AAAA | `@`   | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` |
   | CNAME | `www` | `kiran-darji.github.io` |

3. **Point Pages at it**:
   `gh api -X PUT repos/kiran-darji/b3-frontend/pages -f cname=kiran-darji-b3-blog.com`
4. Once the certificate is issued (can take up to an hour), enforce HTTPS:
   `gh api -X PUT repos/kiran-darji/b3-frontend/pages -F https_enforced=true`

Until the domain is set up, the site is only reachable at
`https://kiran-darji.github.io/b3-frontend/`, where it will not load: the build
uses `/` as its base path, so its assets resolve to the wrong place.
