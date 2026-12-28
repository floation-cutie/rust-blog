"""Check the reader routes on the standalone image or through Caddy."""

from html import unescape
from http.client import HTTPException
import re
import time
from xml.etree import ElementTree


def get(connection, path, content_type):
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        if response.status != 200 or response.headers.get_content_type() != content_type:
            raise RuntimeError(f"{path} returned {response.status} {response.getheader('Content-Type')}")
        body = response.read()
        if not body:
            raise RuntimeError(f"{path} returned an empty response")
        return body
    finally:
        connection.close()


def check_server(connection, origin, *, behind_proxy=False, icp_number=""):
    deadline = time.monotonic() + 20
    while True:
        try:
            health = get(connection, "/healthz", "text/plain")
            break
        except (OSError, HTTPException, RuntimeError):
            if time.monotonic() >= deadline:
                raise
            time.sleep(0.25)

    if health != b"ok":
        raise RuntimeError("Unexpected health response")
    home = get(connection, "/", "text/html")
    footer = home.decode().partition("<footer")[2].partition("</footer>")[0]
    link = 'href="https://beian.miit.gov.cn/"'
    if icp_number:
        if f"{link}>{icp_number}</a>" not in unescape(footer):
            raise RuntimeError("Missing or incorrect ICP filing link")
    elif link in footer:
        raise RuntimeError("Unexpected ICP filing link")
    get(connection, "/static/blog.css", "text/css")
    feed = ElementTree.fromstring(get(connection, "/rss.xml", "application/rss+xml"))
    channel = feed.find("channel")
    if channel is None or channel.findtext("link") != origin + "/":
        raise RuntimeError("RSS channel does not use the public origin")
    self_link = channel.find("{http://www.w3.org/2005/Atom}link[@rel='self']")
    if self_link is None or self_link.get("href") != origin + "/rss.xml":
        raise RuntimeError("RSS self link does not use the public origin")
    items = channel.findall("item")
    if not items:
        raise RuntimeError("The image contains no published posts")
    for item in items:
        link = item.findtext("link", "")
        if not link.startswith(origin + "/posts/") or item.findtext("guid") != link:
            raise RuntimeError("Invalid article URL or GUID in RSS")
    path = items[0].findtext("link").removeprefix(origin)
    if f'href="{path}"'.encode() not in home:
        raise RuntimeError(f"Missing article link on the home page for {path}")
    article = get(connection, path, "text/html")
    tag = re.search(rb'href="(/tags/[a-z0-9-]+)"', article)
    if not tag:
        raise RuntimeError(f"Missing tag link on {path}")
    archive = get(connection, tag[1].decode("ascii"), "text/html")
    if f'href="{path}"'.encode() not in archive:
        raise RuntimeError(f"Missing article link in tag archive for {path}")
    if behind_proxy:
        try:
            connection.request("GET", "/metrics")
            if connection.getresponse().status != 404:
                raise RuntimeError("The proxy must block /metrics")
        finally:
            connection.close()
    elif b"blog_posts " not in get(connection, "/metrics", "text/plain"):
        raise RuntimeError("Missing blog_posts metric")
    print(f"Server passed health, home, CSS, RSS, {path}, tag and metrics checks")
