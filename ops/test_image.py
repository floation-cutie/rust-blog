"""Exercise the release image using only Docker and the Python standard library."""

from http.client import HTTPConnection
import subprocess

from ops.smoke import check_server


IMAGE = "rust-blog:local"
ORIGIN = "https://notes.example.org"


def docker(*args):
    return subprocess.check_output(["docker", *args], text=True).strip()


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
        port = int(address.rsplit(":", 1)[1])
        check_server(HTTPConnection("127.0.0.1", port, timeout=3), ORIGIN)
    except Exception:
        subprocess.run(["docker", "logs", container], check=False)
        raise
    finally:
        docker("rm", "--force", container)


if __name__ == "__main__":
    main()
