#!/usr/bin/env python3
"""Fetch the Analytics page's numbers from Cloudflare and GitHub.

Run daily by .github/workflows/stats.yml. Reads the previous snapshot (if
any), fetches fresh numbers, and writes a new snapshot that keeps the daily
history the APIs forget: GitHub only serves 14 days of repo traffic and
Cloudflare 6 months of page views, so old days are carried over from the
previous snapshot and recent days are overwritten with fresh counts.

    python3 scripts/fetch_stats.py --previous old.json --out stats.json

Needs the environment variables CF_API_TOKEN, CF_ACCOUNT_ID and
GH_STATS_TOKEN (see the README). Standard library only. Fails loudly (non-zero
exit, nothing written) if any request fails, so a bad token never replaces
good history with an empty snapshot.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import sys
import urllib.error
import urllib.request
from collections import Counter

SITE_HOST = "kiran-darji-b3.com"
# Web Analytics site tag (not secret: it identifies the site, it grants nothing).
CF_SITE_TAG = "1a3570083a204ef7b42b58e2d52fd4eb"
GITHUB_USER = "kiran-darji"
# Days of site analytics per run. Cloudflare allows up to 93 in one query.
SITE_DAYS = 90
# Rows kept in each "top N" list.
TOP = 10


def env(name: str) -> str:
    value = os.environ.get(name, "").strip()
    if not value:
        sys.exit(f"missing environment variable {name}")
    return value


def request(url: str, token: str, body: dict | None = None) -> object:
    """GET (or POST `body` as JSON) and return the parsed JSON response."""
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method="GET" if body is None else "POST")
    req.add_header("Authorization", f"Bearer {token}")
    req.add_header("Accept", "application/json")
    req.add_header("User-Agent", "b3-frontend-stats")
    if body is not None:
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            return json.load(resp)
    except urllib.error.HTTPError as err:
        detail = err.read().decode(errors="replace")[:500]
        sys.exit(f"{err.code} from {url}: {detail}")


# --- Cloudflare Web Analytics -------------------------------------------------

CF_QUERY = """
query($account: string!, $filter: AccountRumPageloadEventsAdaptiveGroupsFilter_InputObject!, $referrers: AccountRumPageloadEventsAdaptiveGroupsFilter_InputObject!) {
  viewer { accounts(filter: { accountTag: $account }) {
    daily: rumPageloadEventsAdaptiveGroups(limit: 200, filter: $filter, orderBy: [date_ASC]) {
      count sum { visits } dimensions { date }
    }
    pages: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $filter, orderBy: [count_DESC]) {
      count dimensions { label: requestPath }
    }
    countries: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $filter, orderBy: [count_DESC]) {
      count dimensions { label: countryName }
    }
    devices: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $filter, orderBy: [count_DESC]) {
      count dimensions { label: deviceType }
    }
    browsers: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $filter, orderBy: [count_DESC]) {
      count dimensions { label: userAgentBrowser }
    }
    systems: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $filter, orderBy: [count_DESC]) {
      count dimensions { label: userAgentOs }
    }
    referrers: rumPageloadEventsAdaptiveGroups(limit: %(top)d, filter: $referrers, orderBy: [sum_visits_DESC]) {
      sum { visits } dimensions { label: refererHost }
    }
  } }
}
""" % {"top": TOP}


def fetch_site(today: dt.date) -> dict:
    """Page views and visits per day, and the top pages, countries, referrers,
    devices, browsers and operating systems over the last SITE_DAYS days.
    Only the live domain counts (not localhost), and not bots."""
    token, account = env("CF_API_TOKEN"), env("CF_ACCOUNT_ID")
    first = today - dt.timedelta(days=SITE_DAYS - 1)
    base = [
        {"siteTag": CF_SITE_TAG},
        {"requestHost": SITE_HOST},
        {"bot": 0},
        {"date_geq": first.isoformat(), "date_leq": today.isoformat()},
    ]
    # Referrers: other sites only, not "direct" (empty) or links within this site.
    referrers = base + [{"refererHost_neq": ""}, {"refererHost_neq": SITE_HOST}]
    resp = request(
        "https://api.cloudflare.com/client/v4/graphql",
        token,
        {
            "query": CF_QUERY,
            "variables": {
                "account": account,
                "filter": {"AND": base},
                "referrers": {"AND": referrers},
            },
        },
    )
    if resp.get("errors"):
        sys.exit(f"Cloudflare GraphQL errors: {resp['errors']}")
    data = resp["data"]["viewer"]["accounts"][0]

    def top(rows: list, field: str = "count") -> list:
        out = []
        for row in rows:
            count = row["sum"]["visits"] if field == "visits" else row["count"]
            label = row["dimensions"]["label"]
            if label and count:
                out.append([label, count])
        return out

    return {
        "daily": {
            row["dimensions"]["date"]: [row["count"], row["sum"]["visits"]]
            for row in data["daily"]
        },
        "pages": top(data["pages"]),
        "countries": top(data["countries"]),
        "devices": top(data["devices"]),
        "browsers": top(data["browsers"]),
        "systems": top(data["systems"]),
        "referrers": top(data["referrers"], "visits"),
    }


# --- GitHub -------------------------------------------------------------------

GITHUB_API = "https://api.github.com"


def github(path: str) -> object:
    return request(f"{GITHUB_API}/{path}", env("GH_STATS_TOKEN"))


def strip_prefix(text: str, prefix: str) -> str:
    return text[len(prefix) :] if text.startswith(prefix) else text


# Contributions per repo over a time window. GitHub's own contribution
# calendar can't be used: fetched with my token, it also counts private repos.
CONTRIBUTIONS_QUERY = """
query($login: String!, $from: DateTime!, $to: DateTime!) { user(login: $login) {
  contributionsCollection(from: $from, to: $to) {
    commits: commitContributionsByRepository(maxRepositories: 100) {
      repository { ...repo } contributions(first: 100) { pageInfo { hasNextPage } nodes { occurredAt commitCount } }
    }
    issues: issueContributionsByRepository(maxRepositories: 100) {
      repository { ...repo } contributions(first: 100) { pageInfo { hasNextPage } nodes { occurredAt } }
    }
    pulls: pullRequestContributionsByRepository(maxRepositories: 100) {
      repository { ...repo } contributions(first: 100) { pageInfo { hasNextPage } nodes { occurredAt } }
    }
    reviews: pullRequestReviewContributionsByRepository(maxRepositories: 100) {
      repository { ...repo } contributions(first: 100) { pageInfo { hasNextPage } nodes { occurredAt } }
    }
    created: repositoryContributions(first: 100) {
      pageInfo { hasNextPage } nodes { occurredAt repository { ...repo } }
    }
  }
} }
fragment repo on Repository { isPrivate owner { login } }
"""


def is_my_public_repo(repo: dict) -> bool:
    return not repo["isPrivate"] and repo["owner"]["login"].lower() == GITHUB_USER.lower()


def count_contributions(first: dt.date, last: dt.date, counts: Counter) -> None:
    """Add contributions to my public repos from `first` to `last` (whole
    days, UTC) to `counts`, by day. A window with more than a page of any
    kind is split in half and fetched again, so nothing is cut off."""
    resp = request(
        f"{GITHUB_API}/graphql",
        env("GH_STATS_TOKEN"),
        {
            "query": CONTRIBUTIONS_QUERY,
            "variables": {
                "login": GITHUB_USER,
                "from": f"{first.isoformat()}T00:00:00Z",
                "to": f"{last.isoformat()}T23:59:59Z",
            },
        },
    )
    if resp.get("errors"):
        sys.exit(f"GitHub GraphQL errors: {resp['errors']}")
    data = resp["data"]["user"]["contributionsCollection"]

    # (repo, [(day, count), ...]) for every kind, and whether any was cut off.
    found, cut_off = [], False
    for kind in ("commits", "issues", "pulls", "reviews"):
        for group in data[kind]:
            nodes = group["contributions"]["nodes"]
            cut_off |= group["contributions"]["pageInfo"]["hasNextPage"]
            found.append(
                (group["repository"], [(n["occurredAt"][:10], n.get("commitCount", 1)) for n in nodes])
            )
    created = data["created"]
    cut_off |= created["pageInfo"]["hasNextPage"]
    for node in created["nodes"]:
        found.append((node["repository"], [(node["occurredAt"][:10], 1)]))

    if cut_off and first < last:
        middle = first + (last - first) // 2
        count_contributions(first, middle, counts)
        count_contributions(middle + dt.timedelta(days=1), last, counts)
        return
    if cut_off:
        sys.exit(f"more contributions of one kind on {first} than one page holds")
    for repo, days in found:
        if is_my_public_repo(repo):
            for day, count in days:
                counts[day] += count


def fetch_contributions(today: dt.date) -> list:
    """Contributions to my public repos per day for the last year (UTC),
    zero-filled: [[date, count], ...], oldest first."""
    first = today - dt.timedelta(days=364)
    counts = Counter()
    # A month at a time: smaller answers, and fewer windows need splitting.
    start = first
    while start <= today:
        end = min(start + dt.timedelta(days=30), today)
        count_contributions(start, end, counts)
        start = end + dt.timedelta(days=1)
    return [
        [day.isoformat(), counts[day.isoformat()]]
        for day in (first + dt.timedelta(days=i) for i in range(365))
    ]


def fetch_github(today: dt.date) -> dict:
    """My public, non-fork repos with their stats; languages across them; their
    traffic per day; and the top referrers and pages over the last 14 days."""
    # /users/<name>/repos only lists public repos; checked again in case.
    repos = [
        repo
        for repo in github(f"users/{GITHUB_USER}/repos?per_page=100&type=owner&sort=pushed")
        if not repo["fork"] and not repo["private"] and repo.get("visibility", "public") == "public"
    ]
    out_repos, traffic = [], {}
    languages, referrers, paths = Counter(), Counter(), Counter()
    for repo in repos:
        name = repo["name"]
        full = f"{GITHUB_USER}/{name}"
        # Watchers: the list endpoint's `watchers_count` is really stars.
        details = github(f"repos/{full}")
        out_repos.append(
            {
                "name": name,
                "description": repo["description"],
                "url": repo["html_url"],
                "language": repo["language"],
                "stars": repo["stargazers_count"],
                "forks": repo["forks_count"],
                "watchers": details["subscribers_count"],
                "archived": repo["archived"],
            }
        )
        languages.update(github(f"repos/{full}/languages"))
        traffic[name] = {
            kind: {
                day["timestamp"][:10]: [day["count"], day["uniques"]]
                for day in github(f"repos/{full}/traffic/{kind}")[kind]
            }
            for kind in ("views", "clones")
        }
        for row in github(f"repos/{full}/traffic/popular/referrers"):
            referrers[row["referrer"]] += row["count"]
        for row in github(f"repos/{full}/traffic/popular/paths"):
            # "/kiran-darji/repo/blob/main/x" -> "repo/blob/main/x"
            paths[strip_prefix(row["path"], f"/{GITHUB_USER}/")] += row["count"]
    return {
        "contributions": fetch_contributions(today),
        "repos": out_repos,
        "languages": [[name, count] for name, count in languages.most_common(TOP)],
        "traffic": traffic,
        "referrers": [[name, count] for name, count in referrers.most_common(TOP)],
        "paths": [[name, count] for name, count in paths.most_common(TOP)],
    }


# --- Merging with the previous snapshot ----------------------------------------


def merge_days(old: dict, new: dict) -> dict:
    """Days from both, with `new`'s counts winning: it has the final count
    for days `old` saw only part of."""
    merged = dict(old)
    merged.update(new)
    return dict(sorted(merged.items()))


def merge(previous: dict, site: dict, gh: dict) -> dict:
    """The new snapshot, keeping daily history from `previous`. A repo that's
    gone (deleted, renamed or made private) drops out with its history."""
    old_site = previous.get("site", {})
    site["daily"] = merge_days(old_site.get("daily", {}), site["daily"])
    old_traffic = previous.get("github", {}).get("traffic", {})
    for name, kinds in gh["traffic"].items():
        for kind, days in kinds.items():
            kinds[kind] = merge_days(old_traffic.get(name, {}).get(kind, {}), days)
    return {
        "updated": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "site": site,
        "github": gh,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--previous", help="the last snapshot, to keep its history")
    parser.add_argument("--out", required=True, help="where to write the new snapshot")
    args = parser.parse_args()

    previous = {}
    if args.previous and os.path.exists(args.previous):
        with open(args.previous, encoding="utf-8") as file:
            previous = json.load(file)

    today = dt.datetime.now(dt.timezone.utc).date()
    snapshot = merge(previous, fetch_site(today), fetch_github(today))
    with open(args.out, "w", encoding="utf-8") as file:
        json.dump(snapshot, file, indent=1, sort_keys=True, ensure_ascii=False)
        file.write("\n")
    print(
        f"wrote {args.out}: {len(snapshot['site']['daily'])} site days, "
        f"{len(snapshot['github']['repos'])} repos"
    )


if __name__ == "__main__":
    main()
