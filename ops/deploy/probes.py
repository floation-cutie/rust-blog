"""Verify the candidate through private HTTPS against the staged catalog."""

from collections import defaultdict
from html import unescape
import json
import re
import subprocess
from xml.etree import ElementTree

from ops.smoke import get


def catalog(tool, root, digest):
    output = subprocess.check_output(
        [tool, "inspect", root / "releases" / digest, digest], timeout=60,
    )
    return json.loads(output)


def missing(connection, path):
    try:
        connection.request("GET", path)
        if connection.getresponse().status != 404:
            raise RuntimeError(f"Withdrawn route still available at {path}")
    finally:
        connection.close()


def check_routes(connection, origin, directory, posts, previous):
    def page(path):
        return get(connection, path, "text/html").decode()

    def links(html):
        return re.findall(r'href="/posts/([a-z0-9-]+)"', html)

    ordered = [slug for slug, _, _ in posts]
    home = re.findall(r'<h2><a href="/posts/([a-z0-9-]+)">(.*?)</a>', page("/"), re.S)
    tags = page("/tags")
    if ([(s, unescape(t)) for s, t in home] != [(s, t) for s, t, _ in posts]
            or links(tags) != ordered):
        raise RuntimeError("Home or tag index differs from the verified catalog")

    groups = defaultdict(list)
    for slug, _, topics in posts:
        for topic in topics:
            groups[topic].append(slug)
    counts = re.findall(r'href="/tags/([a-z0-9-]+)"[^>]*>[^<]*<span>\((\d+)\)', tags)
    if {tag: int(n) for tag, n in counts} != {tag: len(rows) for tag, rows in groups.items()}:
        raise RuntimeError("Incorrect tag counts")
    for tag, slugs in groups.items():
        if links(page(f"/tags/{tag}")) != slugs:
            raise RuntimeError(f"Incorrect posts for {tag}")

    feed = ElementTree.fromstring(get(connection, "/rss.xml", "application/rss+xml"))
    items = [(item.findtext("link"), item.findtext("title"),
              [tag.text for tag in item.findall("category")])
             for item in feed.findall("channel/item")]
    if items != [(f"{origin}/posts/{s}", t, tags) for s, t, tags in posts[:20]]:
        raise RuntimeError("RSS differs from the verified catalog")

    for slug in ordered:
        fragment = (directory / f"{slug}.html").read_text()
        if fragment not in page(f"/posts/{slug}"):
            raise RuntimeError(f"Stale body for {slug}")
    for slug in {s for s, _, _ in previous} - set(ordered):
        missing(connection, f"/posts/{slug}")
    for tag in {tag for _, _, topics in previous for tag in topics} - groups.keys():
        missing(connection, f"/tags/{tag}")
