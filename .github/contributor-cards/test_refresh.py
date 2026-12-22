import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import refresh


class RefreshTests(unittest.TestCase):
    def test_unrelated_render_failure_does_not_delay_thanks_or_drop_later_cards(self):
        data = {"people": [{"login": n} for n in ["alice", "bob", "carol"]]}
        events = []
        def build(login, data):
            events.append(login)
            if login == "bob":
                raise OSError("no image")
            return dict(login=login, tier="Contributor", rank=1, total=3, lang="en", prs=1)
        def run(*args):
            if "comment" in args:
                events.append("thanks")
                return ""
            return json.dumps({"author": {"login": "alice"}, "comments": []})
        with tempfile.TemporaryDirectory() as work, patch.object(refresh, "BRANCH", work), \
                patch.object(refresh.make, "WORK", work), patch.object(refresh, "run", side_effect=run), \
                patch.object(refresh, "load_with", return_value=data), patch.object(refresh.make, "build", side_effect=build), \
                patch.object(refresh, "comments", return_value=("d", {})), patch.object(refresh, "discuss", return_value="url"), \
                patch.object(refresh, "publish") as publish:
            self.assertFalse(refresh.refresh(42))
        self.assertEqual(events, ["alice", "thanks", "bob", "carol"])
        self.assertEqual([c.args[0] for c in publish.call_args_list], [["alice"], ["carol"]])

    @patch.object(refresh, "discuss", side_effect=[OSError(), "ok"])
    def test_retry_still_reaches_later_discussions_after_one_failure(self, discuss):
        data = {"people": [{"login": n} for n in ["alice", "bob", "carol"]]}
        self.assertFalse(refresh.reconcile_ranks(data, "alice", "d", {"bob": True, "carol": True}))
        self.assertEqual([c.args[0] for c in discuss.call_args_list], ["bob", "carol"])

    @patch.object(refresh, "publish")
    @patch.object(refresh, "load_with", return_value={"people": []})
    @patch.object(refresh.make, "build", return_value={
        "login": "contributor", "tier": "Contributor", "rank": 4,
        "total": 12, "lang": "en", "prs": 1,
    })
    @patch.object(refresh, "comments", return_value=("discussion", {}))
    @patch.object(refresh, "discuss", return_value="https://github.com/acme/project/discussions/1#discussioncomment-2")
    @patch.object(refresh, "run", side_effect=[
        json.dumps({"author": {"login": "contributor"}}),
        json.dumps({"comments": []}),
        "",
        json.dumps({"author": {"login": "contributor"}}),
        json.dumps({"comments": [{"body": refresh.THANKS}]}),
    ])
    def test_refresh_publishes_card_and_posts_thanks(
        self, run, discuss, comments, build, load_with, publish
    ):
        with tempfile.TemporaryDirectory() as work, patch.object(refresh.make, "WORK", work):
            self.assertTrue(refresh.refresh(42))
        publish.assert_called_once_with(["contributor"], "Cards for contributor after #42")
        build.assert_called_once()
        discuss.assert_called_once()
        self.assertEqual(run.call_count, 3)
        # Rebuilding an existing card should not send a second thank-you.
        with tempfile.TemporaryDirectory() as work, patch.object(refresh.make, "WORK", work):
            self.assertTrue(refresh.refresh(42))
        self.assertEqual(run.call_count, 5)
        self.assertEqual(sum(c.args[:3] == ("gh", "pr", "comment") for c in run.call_args_list), 1)

    @patch.object(refresh, "publish")
    @patch.object(refresh.make, "build")
    @patch.object(refresh, "run", return_value=json.dumps({"author": {"login": "erkamyaman"}}))
    def test_owner_is_excluded(self, run, build, publish):
        self.assertTrue(refresh.refresh(43))
        build.assert_not_called()
        publish.assert_not_called()

    @patch.object(refresh, "publish")
    @patch.object(refresh.make, "build")
    @patch.object(refresh, "run", return_value=json.dumps({"author": {"login": "dependabot[bot]"}}))
    def test_bot_is_excluded(self, run, build, publish):
        self.assertTrue(refresh.refresh(44))
        build.assert_not_called()
        publish.assert_not_called()



class StaleRankTests(unittest.TestCase):
    def test_retry_repairs_existing_discussion_even_when_publication_is_current(self):
        with tempfile.TemporaryDirectory() as branch, patch.object(refresh, "BRANCH", branch), \
                patch.object(refresh.make, "WORK", branch), patch.object(refresh, "gql") as gql:
            data = {"people": [{"login": "alice"}, {"login": "bob"}, {"login": "carol"}]}
            for rank, person in enumerate(data["people"], 1):
                folder = Path(branch, person["login"])
                folder.mkdir()
                stats = dict(person, rank=rank, total=3, tier="Contributor", prs=1)
                (folder / "stats.json").write_text(json.dumps(stats))
            self.assertEqual(refresh.stale_rank_logins(data), [])
            comment = {"id": "old", "url": "link", "body": "stale", "viewerCanUpdate": True}
            found = {"bob": comment}
            refresh.reconcile_ranks(data, "alice", "thread", found)
            gql.assert_called_once()
            self.assertEqual(gql.call_args.kwargs["c"], "old")
            comment["body"] = refresh.body("bob", branch)
            refresh.reconcile_ranks(data, "alice", "thread", found)
            gql.assert_called_once()

    def test_detects_changed_rank_and_total_only(self):
        with tempfile.TemporaryDirectory() as branch:
            people = [{"login": "alice"}, {"login": "bob"}, {"login": "carol"}]
            previous = {
                "alice": {"rank": 1, "total": 3},
                "bob": {"rank": 3, "total": 3},
                "carol": {"rank": 3, "total": 2},
            }
            for login, stats in previous.items():
                directory = os.path.join(branch, login)
                os.makedirs(directory)
                with open(os.path.join(directory, "stats.json"), "w", encoding="utf-8") as file:
                    json.dump(stats, file)

            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins({"people": people}),
                    ["bob", "carol"],
                )

    def test_missing_stats_are_rebuilt(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins({"people": [{"login": "alice"}]}),
                    ["alice"],
                )

    def test_excludes_current_pr_author(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins(
                        {"people": [{"login": "alice"}]},
                        exclude={"alice"},
                    ),
                    [],
                )

    def test_ignores_bot_accounts(self):
        with tempfile.TemporaryDirectory() as branch:
            with patch.object(refresh, "BRANCH", branch):
                self.assertEqual(
                    refresh.stale_rank_logins(
                        {"people": [{"login": "dependabot[bot]"}]}
                    ),
                    [],
                )


if __name__ == "__main__":
    unittest.main()
