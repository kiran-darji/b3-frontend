# b3-frontend

## Development

Requires [rustup](https://rustup.rs/) and [just](https://github.com/casey/just).
The toolchain is pinned in `rust-toolchain.toml` and installed automatically.
This is a client-side rendered [Leptos](https://leptos.dev/) site built with
[trunk](https://trunkrs.dev/) (`cargo install trunk --locked`). `just lint` and
`just fmt` also need [leptosfmt](https://github.com/bram209/leptosfmt)
(`cargo install leptosfmt --locked`), which formats Leptos `view!` macros.

```sh
just serve    # dev server with live reload on http://127.0.0.1:8080
just release  # optimised static site in dist/
just build  # compile
just test   # run tests
just lint   # format check (cargo fmt + leptosfmt) and clippy
just fmt    # auto-format (leptosfmt, then cargo fmt)
just add X  # add a dependency (cargo add)
just stats  # download the live analytics snapshot (see Analytics page below)
```

`dist/` is plain HTML, JS, wasm and CSS: deploy it to any static host.

Every pull request to `main` runs `just lint`, `just test` and a release build
on GitHub Actions (`.github/workflows/ci.yml`).

## Layout

```
Cargo.toml              # package metadata + dependencies
index.html              # trunk entry point: links the wasm, CSS and assets
Trunk.toml              # trunk build/serve settings
style/                  # stylesheets, one per area, linked in order in index.html:
                        #   base, layout, banner, profile, card, expand, panel,
                        #   posts, filters, calendar, timeline, skills, prose,
                        #   analytics
public/                 # static files copied to dist/public/ as-is
src/main.rs             # wasm entry point, mounts App to <body>
src/lib.rs              # module list
src/site.rs             # site content: name, nav links, profile, bio, links
src/app.rs              # root component: router, page shell, routes
src/components/         # UI pieces: banner, profile, post card, details and tabs,
                        #   calendar, charts, filters/ (the posts filter controls)
src/pages/              # one module per route (home, posts, career, analytics,
                        #   not found)
src/posts.rs            # Post type + the generated list of posts
src/filter.rs           # filtering posts by date and tags (logic, tested)
src/dates.rs            # Date type and calendar arithmetic (tested)
src/jobs.rs             # Job type + the generated list of jobs
src/timeline_graph.rs   # lays out the timeline's branches (tested)
src/skills.rs           # the skills on the Career page (edit here)
src/stats.rs            # Stats types + the generated analytics snapshot (tested)
scripts/fetch_stats.py  # fetches the analytics snapshot (run daily by stats.yml)
build/                  # build script: turns content/ into Rust data at build time
                        #   (content.rs shared, posts.rs, jobs.rs, stats.rs)
content/posts/          # blog posts, one Markdown file each
content/jobs/           # jobs for the Career page, one Markdown file each
content/stats.sample.json  # made-up analytics, for `just serve` without a snapshot
```

To change what the site says (name, bio, links), edit `src/site.rs`.

To add a page: create `src/pages/<name>.rs` and declare it in
`src/pages/mod.rs`, add a `Link` to `NAV_LINKS` in `src/site.rs`, and add a
matching `<Route>` in `src/app.rs`.

## Writing a post

Each post is one Markdown file in `content/posts/`, named
`YYYY-MM-DD-slug.md`. Posts expand in place on the Posts page. Expanding one
sets the address to `/posts#<slug>`; opening that link expands the post and
scrolls to it. A post's body (and its images) only loads when it's first
expanded. The Posts page can be filtered by date (pick a day on the calendar,
or add an end date for a range) and by tags (a post matches if it has any
ticked tag); tags come from each post's `tags`, so there's no list to
maintain. Start the file with a TOML header between `+++` lines:

```markdown
+++
title = "Hello, world"
date = 2026-12-20            # must match the date in the file name
summary = "One or two sentences for the posts list (plain text)."
tags = ["electronics"]       # optional; lowercase letters, digits and hyphens
draft = true                 # optional: shown in `just serve`, left out of releases
tabs = true                  # optional: show each `##` section as a tab
+++

The body, in Markdown. Start sections at `##`: the build shifts headings down a
level (`##` becomes <h3>) so they sit under the post's title.
```

- **Tabs**: for a long post, `tabs = true` shows one `##` section at a time.
  The text before the first `##` stays above the tabs, each `##` heading
  becomes a tab's name (as plain text), and each section ends with a button
  to the next. Sections start at `###` inside a tab. The build fails if a
  tabbed post has no `##` headings.
- **Images**: put them in `public/posts/<slug>/` and link with
  `![Alt text](/public/posts/<slug>/photo.jpg)`.
- **Preview**: `just serve` rebuilds when a post changes, drafts included.
- **Publish**: set `draft = false` (or remove it) and release as usual.

The build script (`build/`) renders the Markdown to HTML when the site is
built, so the browser downloads finished HTML and no Markdown parser. A
malformed post (bad header, or a file name that doesn't match its date) fails
the build with its path. `content/posts/2026-12-13-first-post.md` is a working
example to copy.

## Adding a job

Each job on the Career page is one Markdown file in `content/jobs/`,
named `<slug>.md` (lowercase letters, digits and hyphens). They're shown as
on a CV: current jobs first, then by end month, most recent first. Start the file with a TOML header between
`+++` lines:

```markdown
+++
title = "Data Scientist"
company = "Company name"
location = "City, Country"   # optional
start = "2022-03"            # year and month
end = "2024-01"              # optional: leave out for a current job ("Present")
alongside = "other-job"      # optional: ran alongside the job in other-job.md
labels = ["part-time"]       # optional: small tags, e.g. placement, voluntary
+++

What the role involved, in Markdown: responsibilities, projects, tools.
```

The title, company and dates are shown on the timeline; clicking a job
expands the body underneath. A malformed job (bad header, a month that isn't
`YYYY-MM`, or an end before the start) fails the build with its path.
Education goes here too: a degree is a job with the university as the
`company`.

A job with `alongside` is drawn as a branch off the timeline's main line,
like a git branch: the branch runs beside every job it overlapped, splitting
off where it started and joining back where it ended. It must name a job
that isn't itself a branch and whose dates cover its own, or the build
fails. Jobs without `alongside` share the main line. If one branch ends
just before the next begins, they share a lane: the first joins back, then
the next splits off.

The **Skills** button beside the Career heading opens a panel listing
skills by group. Edit them in `src/skills.rs`.

## Deployment

The site deploys to GitHub Pages on the custom domain
<https://kiran-darji-b3.com/> via `.github/workflows/deploy.yml`.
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

The domain is registered with Cloudflare, which also hosts its DNS. It's
verified on the GitHub account and set on the repo's Pages site, with HTTPS
enforced. GitHub issues and renews the certificate itself.

`CNAME` records the domain. With an Actions-based Pages deploy, GitHub ignores
a `CNAME` file in the build output, so the domain is set in repo settings
instead. If it ever needs setting up again:

1. **Verify the domain** (prevents takeover): in your *account* settings, not
   the repo's (profile picture → Settings → Pages → *Add a domain*), then add
   the TXT record it shows in Cloudflare and click *Verify*.
2. **DNS records** in Cloudflare (DNS → Records), each set to *DNS only*
   (grey cloud), not proxied, so GitHub can issue the HTTPS certificate:

   | Type | Name | Value |
   |------|------|-------|
   | A    | `@`   | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` |
   | AAAA | `@`   | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` |
   | CNAME | `www` | `kiran-darji.github.io` |

   Each address is a separate record.
3. **Pages settings**: repo Settings → Pages → *Source*: GitHub Actions.
   The `github-pages` environment's deployment branches are limited to `release`.
4. **Point Pages at the domain**:
   `gh api -X PUT repos/kiran-darji/b3-frontend/pages -f cname=kiran-darji-b3.com`
5. Once the certificate is issued (usually minutes, up to an hour), enforce HTTPS:
   `gh api -X PUT repos/kiran-darji/b3-frontend/pages -F https_enforced=true`

Check the records with `dig +short kiran-darji-b3.com`, which should list the
four `185.199.x.153` addresses.

### Analytics

Page views are counted with [Cloudflare Web Analytics](https://developers.cloudflare.com/web-analytics/)
(cookieless, no consent banner needed). Because the DNS records are *DNS only*,
Cloudflare can't inject the beacon itself, so `index.html` loads it with the
site's token; SPA mode counts client-side route changes. See the stats in the
Cloudflare dashboard under Analytics & Logs → Web Analytics →
`kiran-darji-b3.com`. Visits to `localhost` are recorded too but filtered by
hostname in the dashboard.

The site only works on the custom domain: at
`https://kiran-darji.github.io/b3-frontend/` it will not load, because the build
uses `/` as its base path, so its assets resolve to the wrong place.

### Analytics page

`/analytics` shows visits to this site (from Cloudflare Web Analytics) and my
public GitHub repos: the contribution calendar, languages, stars and forks, and
repo traffic (views, clones, referrers, popular pages). All of it is free.

**Showing or hiding it:** set `SHOW_ANALYTICS` in `src/site.rs` and redeploy.
It's `false` for now: the banner has no Analytics link and `/analytics` shows
"Page not found", but the content is still rendered into the page, hidden, in
`<section id="analytics" hidden>`. The site is rendered by wasm, so a scraper
has to run JavaScript (a headless browser such as Playwright) to see it; a
plain HTTP fetch (`curl`) gets the empty `index.html`, as for every page.

**Public repos only:** the repos, languages and traffic come from my public,
non-fork repos. The contribution calendar counts only contributions (commits,
issues, pull requests, reviews, new repos) to my own public repos. It's built
from GitHub's per-repo breakdown, because GitHub's ready-made calendar, fetched
with my token, also counts private repos.

The numbers can't be fetched from the browser (the APIs need tokens), so they're
fetched once a day and built into the site:

1. `.github/workflows/stats.yml` runs daily at 05:17 UTC (or from the Actions
   tab). It runs `scripts/fetch_stats.py`, which writes a snapshot,
   `stats.json`, and commits it to the **`stats` branch** (only that file; it
   keeps `main` and `release` free of daily commits). Then it starts the deploy.
2. The deploy copies `stats.json` to `content/stats.json`, and `build/stats.rs`
   turns it into Rust data, the same way as posts and jobs.

GitHub only keeps 14 days of repo traffic and Cloudflare 6 months of page
views, so each snapshot carries over the daily history from the one before:
the `stats` branch's history is the record. Repo referrers and popular pages
cover the last 14 days. Only public, non-fork repos are shown. Bots and
`localhost` visits are left out.

Cloudflare is only asked for the **last 7 days** each run. Over longer ranges
it samples the data (it counted 1 page view in 10 for 14, 30 and 90 days on
2026-12-17), which is badly wrong for a site this small: a 90-day query showed
10 page views, 0 visits and only `/career`, where the 7-day one showed 16 page
views, 8 visits and every page. So each run keeps the site's breakdowns (top
pages, countries, devices, browsers, operating systems, referrers) per day in
the snapshot, under `site.breakdowns`. A day fetched again replaces the stored
day, and days older than 90 are dropped. The top-10 lists on the page are
summed from those days. They started building up on 2026-12-17, so they
cover fewer than 90 days until mid-March 2027. The fetch prints a warning (and
carries on) if Cloudflare ever samples a 7-day query, or a breakdown hits its
1,000-row limit.

`just serve` uses made-up numbers from `content/stats.sample.json` (marked
*Sample data* on the page) unless you run `just stats` first, which downloads
the live snapshot to `content/stats.json` (ignored by git). Release builds
never use the sample: without a snapshot the page says there are no numbers
yet.

The workflow needs three repository secrets (repo Settings → Secrets and
variables → Actions):

| Secret | What it is |
|--------|------------|
| `CF_API_TOKEN` | Cloudflare API token, *Custom token* with **Account → Account Analytics → Read** (My Profile → API Tokens → Create Token) |
| `CF_ACCOUNT_ID` | The Cloudflare account ID (in the dashboard URL, or Account home → ⋯ → Copy account ID) |
| `GH_STATS_TOKEN` | GitHub fine-grained token (Settings → Developer settings → Fine-grained tokens): resource owner `kiran-darji`, *All repositories*, repository permission **Administration: Read-only** (traffic needs it; Metadata is added automatically) |

Both tokens are read-only. The GitHub token expires: when it does, the
workflow fails (GitHub emails you); make a new one and replace the secret.
To check a run: `gh run list --workflow stats.yml`, or run it now with
`gh workflow run stats.yml`.
