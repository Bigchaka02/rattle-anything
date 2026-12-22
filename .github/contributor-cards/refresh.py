import json, os, shutil, subprocess, sys, time

import make
from comment import body

REPO = make.REPO
REPO_OWNER, REPO_NAME = REPO.split("/")
DISCUSSION = int(os.environ.get("CARDS_DISCUSSION", "1508"))
BRANCH = os.environ.get("CARDS_BRANCH_DIR", os.path.join(make.HERE, "branch"))
SKIP = {"claude"}
DRY = bool(os.environ.get("DRY"))
WAIT = int(os.environ.get("CARDS_WAIT", "0"))
THANKS = "Your Rust Anything badge and cards are"


def run(*cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd, check=True, capture_output=True, text=True).stdout


def gql(query, **vars):
    args = ["gh", "api", "graphql", "-f", f"query={query}"]
    for k, v in vars.items():
        args += ["-F" if k == "b" else "-f", f"{k}={v}"]
    return json.loads(run(*args))["data"]


def skipped(login, owner_ok=False):
    l = login.lower()
    return l in SKIP or (l == make.OWNER and not owner_ok) or l.endswith("[bot]") or l.startswith("app/")


def git(*args):
    return run("git", *args, cwd=BRANCH)


def commit(message):
    name = os.environ.get("CARDS_GIT_NAME", "Erkam Yaman")
    email = os.environ.get("CARDS_GIT_EMAIL") or git("config", "user.email").strip()
    git("-c", f"user.name={name}", "-c", f"user.email={email}", "commit", "-q", "-m", message)


def publish(logins, message):
    if DRY:
        for login in logins:
            src = os.path.join(make.OUT, login)
            print(f"DRY would copy {login}/: {sorted(f for f in os.listdir(src) if not f.startswith('.'))}")
        return
    git("pull", "-q", "--rebase", "origin", "contributors")
    for login in logins:
        src = os.path.join(make.OUT, login)
        dst = os.path.join(BRANCH, login)
        os.makedirs(dst, exist_ok=True)
        for f in os.listdir(src):
            if not f.startswith("."):
                shutil.copy(os.path.join(src, f), dst)
    git("add", "-A")
    if not subprocess.run(["git", "diff", "--cached", "--quiet"], cwd=BRANCH).returncode:
        return
    commit(message)
    try:
        git("push", "-q", "origin", "HEAD:contributors")
    except subprocess.CalledProcessError:
        git("pull", "-q", "--rebase", "origin", "contributors")
        git("push", "-q", "origin", "HEAD:contributors")


def comments():
    after, found = None, {}
    while True:
        cursor = f', after:"{after}"' if after else ""
        q = (f'{{repository(owner:"{REPO_OWNER}",name:"{REPO_NAME}"){{discussion(number:{DISCUSSION}){{id '
             f'comments(first:100{cursor}){{pageInfo{{hasNextPage endCursor}} nodes{{id url body viewerCanUpdate}}}}}}}}}}')
        d = gql(q)["repository"]["discussion"]
        for c in d["comments"]["nodes"]:
            head = c["body"].split("\n", 1)[0].split(":")[0]
            if head.startswith("### @"):
                found.setdefault(head[5:].lower(), c)
        if not d["comments"]["pageInfo"]["hasNextPage"]:
            return d["id"], found
        after = d["comments"]["pageInfo"]["endCursor"]


def discuss(login, d_id, c, *, root=None):
    text = body(login) if root is None else body(login, root)
    if c and c["body"].strip() == text.strip():
        return c["url"]
    if c and not c["viewerCanUpdate"]:
        print(f"warning: no permission to edit {c['url']}, left as is")
        return c["url"]
    tmp = os.path.join(make.WORK, ".c.md")
    with open(tmp, "w", encoding="utf-8") as file:
        file.write(text)
    try:
        if c:
            gql('mutation($c:ID!,$b:String!){updateDiscussionComment(input:{commentId:$c,body:$b}){comment{url}}}', c=c["id"], b="@" + tmp)
            return c["url"]
        return gql('mutation($d:ID!,$b:String!){addDiscussionComment(input:{discussionId:$d,body:$b}){comment{url}}}',
                   d=d_id, b="@" + tmp)["addDiscussionComment"]["comment"]["url"]
    finally:
        os.remove(tmp)


def thanks(login, s, url):
    first = s["prs"] <= 1
    return (f"Thank you @{login}! " + ("Welcome to the contributors. " if first else "")
            + f"{THANKS} {'ready' if first else 'updated'} ({s['tier']}, #{s['rank']} of {s['total']}): {url}")


def load_with(login):
    deadline = time.time() + WAIT
    while True:
        data = make.load(fresh=True)
        if any(c["login"].lower() == login.lower() for c in data["people"]):
            return data
        if time.time() >= deadline:
            return None
        print(f"{login} not in the contributors list yet, checking again in a minute", flush=True)
        time.sleep(60)


def stale_rank_logins(data, exclude=()):
    excluded = {login.lower() for login in exclude}
    people = data["people"]
    total = len(people)
    stale = []

    for rank, person in enumerate(people, start=1):
        login = person["login"]
        if login.lower() in excluded or skipped(login, owner_ok=True):
            continue

        path = os.path.join(BRANCH, login, "stats.json")
        try:
            with open(path, encoding="utf-8") as file:
                previous = json.load(file)
        except (OSError, ValueError):
            stale.append(login)
            continue

        if not isinstance(previous, dict) or previous.get("rank") != rank or previous.get("total") != total:
            stale.append(login)

    return stale


def reconcile_ranks(data, author, d_id, found, failed=()):
    # The published stats remain the source of truth even if a previous run
    # stopped between git push and the last Discussion update. Compare locally
    # on every retry. Only the PR author should get a new comment.
    ok = True
    for person in data["people"]:
        login = person["login"]
        if login in failed or login.lower() == author.lower() or skipped(login, owner_ok=True):
            continue
        comment = found.get(login.lower())
        if comment:
            try:
                discuss(login, d_id, comment, root=BRANCH)
            except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
                print(f"{login}: could not synchronize discussion ({type(error).__name__})")
                ok = False
    return ok


def refresh(pr):
    login = json.loads(run("gh", "pr", "view", str(pr), "-R", REPO, "--json", "author"))["author"]["login"]
    if skipped(login):
        print(f"skip {login}")
        return True

    data = load_with(login)
    if data is None:
        print(f"{login} not in the contributors list yet; GitHub can lag, rerun later")
        return False

    s = make.build(login, data)
    login = s["login"]

    # Deliver the author's card before unrelated rendering or API calls.
    publish([login], f"Cards for {login} after #{pr}")
    d_id, found = comments()
    author_comment = found.get(login.lower())

    if DRY:
        print(f"DRY {login}: {s['tier']} #{s['rank']} lang={s['lang']} comment={author_comment['url'] if author_comment else 'new'}")
        print(body(login))
        for other in stale_rank_logins(data, exclude={login}):
            print(f"DRY {other}: would refresh rank")
        print(thanks(login, s, author_comment["url"] if author_comment else "<new comment url>"))
        return True

    url = discuss(login, d_id, author_comment)

    posted = json.loads(run("gh", "pr", "view", str(pr), "-R", REPO, "--json", "comments"))["comments"]
    if any(THANKS in p["body"] for p in posted):
        print(f"#{pr} already has a thank-you comment")
    else:
        tmp = os.path.join(make.WORK, ".c.md")
        with open(tmp, "w", encoding="utf-8") as file:
            file.write(thanks(login, s, url) + "\n")
        run("gh", "pr", "comment", str(pr), "-R", REPO, "-F", tmp)
        os.remove(tmp)

    print(f"{login}: {s['tier']} #{s['rank']} lang={s['lang']} {url}")
    affected, failed = [], set()
    for other in stale_rank_logins(data, exclude={login}):
        try:
            affected.append(make.build(other, data)["login"])
        except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
            print(f"{other}: could not rebuild card ({type(error).__name__})")
            failed.add(other)
    if affected:
        publish(affected, f"Refresh changed contributor ranks after #{pr}")
        print(f"Updated ranks for {', '.join(affected)}")
    return reconcile_ranks(data, login, d_id, found, failed) and not failed


def rebuild_all():
    data = make.load(fresh=True)
    built = []
    for p in data["people"]:
        if skipped(p["login"], owner_ok=True):
            continue
        s = make.build(p["login"], data)
        built.append(s["login"])
        print(f"{s['rank']:>3} {s['login']:<28} {s['tier']:<17} prs={s['prs']} lang={s['lang']}", flush=True)
    publish(built, "Cards for every contributor")
    d_id, found = comments()
    for login in built:
        c = found.get(login.lower())
        if not c:
            continue
        if DRY:
            print(f"DRY {login}: comment {'unchanged' if c['body'].strip() == body(login).strip() else 'would update'} {c['url']}")
        else:
            discuss(login, d_id, c)
    return True


if __name__ == "__main__":
    ok = True
    for arg in sys.argv[1:]:
        try:
            ok = (rebuild_all() if arg == "all" else refresh(arg)) and ok
        except subprocess.CalledProcessError as e:
            print(f"card refresh failed for {arg}: {(e.stderr or '').strip()[:300]}")
            ok = False
    sys.exit(0 if ok else 1)
