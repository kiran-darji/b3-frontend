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


def fetch_contributions() -> list:
    """The contribution calendar for the last year: [[date, count], ...]."""
    query = """query($login: String!) { user(login: $login) {
      contributionsCollection { contributionCalendar {
        weeks { contributionDays { date contributionCount } }
      } } } }"""
    resp = request(
        f"{GITHUB_API}/graphql",
        env("GH_STATS_TOKEN"),
        {"query": query, "variables": {"login": GITHUB_USER}},
    )
    if resp.get("errors"):
        sys.exit(f"GitHub GraphQL errors: {resp['errors']}")
    calendar = resp["data"]["user"]["contributionsCollection"]["contributionCalendar"]
    return [
        [day["date"], day["contributionCount"]]
        for week in calendar["weeks"]
        for day in week["contributionDays"]
    ]


def fetch_github() -> dict:
    """Public, non-fork repos with their stats; languages across them; their
    traffic per day; and the top referrers and pages over the last 14 days."""
    # /users/<name>/repos only lists public repos, so private ones never leak.
    repos = [
        repo
        for repo in github(f"users/{GITHUB_USER}/repos?per_page=100&type=owner&sort=pushed")
        if not repo["fork"]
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
        "contributions": fetch_contributions(),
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
    snapshot = merge(previous, fetch_site(today), fetch_github())
    with open(args.out, "w", encoding="utf-8") as file:
        json.dump(snapshot, file, indent=1, sort_keys=True, ensure_ascii=False)
        file.write("\n")
    print(
        f"wrote {args.out}: {len(snapshot['site']['daily'])} site days, "
        f"{len(snapshot['github']['repos'])} repos"
    )


if __name__ == "__main__":
    main()
