"""Verify the real hostname over loopback, independently of public DNS."""

from http.client import HTTPConnection
from pathlib import Path
import socket
import ssl

from ops.deploy.receive import read_filing
from ops.smoke import check_server


DOMAIN = "wesleywang.top"
ORIGIN = f"https://{DOMAIN}"


class LocalHTTPS(HTTPConnection):
    """Send the canonical Host and TLS SNI even on ephemeral test ports."""

    def __init__(self, port, context):
        super().__init__(DOMAIN, timeout=3)
        self.local_port = port
        self.context = context

    def connect(self):
        raw = socket.create_connection(("127.0.0.1", self.local_port), self.timeout)
        self.sock = self.context.wrap_socket(raw, server_hostname=DOMAIN)


def verify_domain(filing, *, http_port=80, https_port=443, ca=None):
    if not filing:
        raise ValueError("Expected the approved filing number")
    tls = ssl.create_default_context(cadata=ca)
    check_server(LocalHTTPS(https_port, tls), ORIGIN, behind_proxy=True, icp_number=filing)

    # Inspect the redirect without following it out to the network.
    http = HTTPConnection("127.0.0.1", http_port, timeout=3)
    try:
        path = "/rss.xml?check=redirect"
        http.request("GET", path, headers={"Host": DOMAIN})
        response = http.getresponse()
        if response.status != 308 or response.getheader("Location") != ORIGIN + path:
            raise RuntimeError("Expected a permanent HTTPS redirect preserving the request URI")
    finally:
        http.close()
    print(f"Verified {ORIGIN} over loopback including the HTTP redirect")


if __name__ == "__main__":
    verify_domain(read_filing(Path.home() / ".config/rust-blog"))
