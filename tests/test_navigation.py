"""Check offline navigation, including links in generated reading copies."""

from pathlib import Path
import re
import unittest
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
AREAS = ("ingestion", "game", "engine", "visualization")


def local_targets(document):
    # Only inline Markdown destinations are checkout paths. Historical commands
    # and commit references in prose or backticks need no local counterpart.
    for raw in re.findall(r"\]\(([^)\s]+)\)", document.read_text(encoding="utf-8")):
        link = urlsplit(raw)
        if not link.scheme and not link.netloc and link.path:
            yield (document.parent / unquote(link.path)).resolve()


class NavigationTests(unittest.TestCase):
    def test_local_links(self):
        documents = list(ROOT.glob("*.md"))
        for area in (*AREAS, "docs", "data"):
            documents.extend((ROOT / area).rglob("*.md"))
        for document in documents:
            for target in set(local_targets(document)):
                with self.subTest(document=document.relative_to(ROOT), target=target):
                    self.assertTrue(target.is_relative_to(ROOT) and target.exists())

    def test_entry_points(self):
        guides = {ROOT / area / "README.md" for area in AREAS}
        register = ROOT / "ingestion/sources.md"
        for name in ("README.md", "AGENTS.md"):
            links = set(local_targets(ROOT / name))
            for target in guides | {register, ROOT / "docs/index.md"}:
                self.assertIn(target, links, name)
        self.assertIn(register, local_targets(ROOT / "ingestion/README.md"))
        self.assertIn(ROOT / "source/CampaignNorthAfrica.pdf", local_targets(register))

    def test_review_destinations(self):
        review = ROOT / "visualization"
        links = set(local_targets(review / "README.md"))
        for name in ("review.html", "review-logs.html", "map-review.html"):
            self.assertIn(review / name, links)
            self.assertTrue((review / name).is_file(), name)
