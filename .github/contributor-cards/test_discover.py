import unittest
from unittest import mock

from discover import discover_prs


def pr(number, commit, login):
    return {"number": number, "mergeCommit": {"oid": commit} if commit else None,
            "author": {"login": login} if login else None}


def page(*records):
    return {"data": {"repository": {"pullRequests": {"nodes": list(records)}}}}


class DiscoveryTests(unittest.TestCase):
    def discover(self, commits, records):
        compare = [{"commits": [{"sha": sha} for sha in group]} for group in commits]
        def pages(endpoint, *args):
            if endpoint == "graphql":
                self.assertIn("owner=acme", args)
                self.assertIn("name=project", args)
                return records
            self.assertEqual(endpoint, "repos/acme/project/compare/old...new?per_page=100")
            return compare
        return discover_prs("acme/project", "old", "new", pages)

    def test_regular_owner_merge_discovers_contributor_pr(self):
        self.assertEqual(self.discover([["head", "merge"]], [page(pr(42, "merge", "alice"))]), [42])

    def test_grouped_push_with_outer_only_commit_associations(self):
        # In #2324 each /commits/<sha>/pulls response identified the owner.
        # The two other PRs had independent merge records and the same author.
        result = self.discover(
            [["first", "second"], ["third", "outer"]],
            [page(pr(2324, "outer", "acme"), pr(2323, "second", "Elecash")),
             page(pr(2321, "first", "elecash"), pr(8, "outside", "old-contributor"),
                  pr(5, None, "unmerged"), pr(6, "first", None), pr(7, "third", "Bob"))],
        )
        # The existing refresh step filters the owner and bots.
        self.assertEqual(result, [2324, 2323, 7])

    def test_squash_merge_is_discovered(self):
        self.assertEqual(self.discover([["squash"]], [page(pr(23, "squash", "author"))]), [23])

    def test_direct_push_and_initial_push_do_not_discover_prs(self):
        self.assertEqual(self.discover([["direct"]], [page(pr(4, "earlier", "alice"))]), [])
        pages = mock.Mock()
        self.assertEqual(discover_prs("acme/project", "0" * 40, "new", pages), [])
        pages.assert_not_called()


if __name__ == "__main__":
    unittest.main()
