"""Find PRs whose merge commits became reachable in this push to main."""
import json
import subprocess
import sys


def gh_pages(*args):
    result = subprocess.run(
        ["gh", "api", "--paginate", "--slurp", *args],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


# Commit associations can return just the outer PR for every commit of a group.
# Ask for independent merge records in this repository. Project only the three
# fields needed, including for older PRs that were merged indirectly.
MERGED = """
query($owner: String!, $name: String!, $endCursor: String) {
  repository(owner: $owner, name: $name) {
    pullRequests(states: MERGED, baseRefName: "main", first: 100, after: $endCursor,
                 orderBy: {field: CREATED_AT, direction: DESC}) {
      pageInfo { hasNextPage endCursor }
      nodes { number mergeCommit { oid } author { login } }
    }
  }
}
"""


def discover_prs(repo, before, after, pages=gh_pages):
    if not before or not after or before == "0" * 40 or before == after:
        return []
    owner, name = repo.split("/")
    compare = pages(f"repos/{repo}/compare/{before}...{after}?per_page=100")
    commits = {item["sha"] for page in compare for item in page["commits"]}
    if not commits:
        return []
    merged = pages("graphql", "-f", f"query={MERGED}", "-f", f"owner={owner}", "-f", f"name={name}")
    recipients = {}
    for page in merged:
        for pr in page["data"]["repository"]["pullRequests"]["nodes"]:
            login = (pr.get("author") or {}).get("login") or ""
            number = pr["number"]
            if ((pr.get("mergeCommit") or {}).get("oid") in commits and login
                    and type(number) is int and number > 0):
                recipients.setdefault(login.casefold(), number)
    return list(recipients.values())


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: discover.py OWNER/REPO BEFORE AFTER")
    print(" ".join(map(str, discover_prs(*sys.argv[1:]))))
