"""Exercise the release image using only Docker and the Python standard library."""

from http.client import HTTPConnection, HTTPException
import subprocess
import time
from xml.etree import ElementTree


IMAGE = "rust-blog:local"
ORIGIN = "https://notes.example.org"


def docker(*args):
    return subprocess.check_output(["docker", *args], text=True).strip()


def get(port, path, content_type):
    connection = HTTPConnection("127.0.0.1", port, timeout=3)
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


def check_server(port):
    deadline = time.monotonic() + 20
    while True:
        try:
            health = get(port, "/healthz", "text/plain")
            break
        except (OSError, HTTPException):
            if time.monotonic() >= deadline:
                raise
            time.sleep(0.25)

    if health != b"ok":
        raise RuntimeError("Unexpected health response")
    home = get(port, "/", "text/html")
    get(port, "/static/blog.css", "text/css")
    feed = ElementTree.fromstring(get(port, "/rss.xml", "application/rss+xml"))
    channel = feed.find("channel")
    if channel is None or channel.findtext("link") != ORIGIN + "/":
        raise RuntimeError("RSS channel does not use the public origin")
    self_link = channel.find("{http://www.w3.org/2005/Atom}link[@rel='self']")
    if self_link is None or self_link.get("href") != ORIGIN + "/rss.xml":
        raise RuntimeError("RSS self link does not use the public origin")
    item = channel.find("item")
    if item is None:
        raise RuntimeError("The image contains no published posts")
    link = item.findtext("link", "")
    if not link.startswith(ORIGIN + "/posts/") or item.findtext("guid") != link:
        raise RuntimeError("Invalid article URL or GUID in RSS")
    path = link.removeprefix(ORIGIN)
    if f'href="{path}"'.encode() not in home:
        raise RuntimeError(f"Missing article link on the home page for {path}")
    get(port, path, "text/html")
    if b"blog_posts " not in get(port, "/metrics", "text/plain"):
        raise RuntimeError("Missing blog_posts metric")
    print(f"Image passed health, home, CSS, RSS, {path} and metrics checks")


def main():
    metadata = docker("image", "inspect", "--format", "{{.Os}}/{{.Architecture}} {{.Config.User}}", IMAGE)
    if metadata != "linux/amd64 65532:65532":
        raise RuntimeError(f"Unexpected image platform or runtime user: {metadata}")
    container = docker(
        "run", "--detach", "--read-only", "--pull=never", "--platform=linux/amd64",
        "--publish", "127.0.0.1::8080", "--env", f"BLOG_PUBLIC_ORIGIN={ORIGIN}", IMAGE,
    )
    try:
        address = docker("port", container, "8080/tcp")
        check_server(int(address.rsplit(":", 1)[1]))
    except Exception:
        subprocess.run(["docker", "logs", container], check=False)
        raise
    finally:
        docker("rm", "--force", container)


if __name__ == "__main__":
    main()
