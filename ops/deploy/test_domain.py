import unittest
from unittest.mock import Mock, patch

from ops.deploy.domain import DOMAIN, LocalHTTPS, verify_domain


class DomainTests(unittest.TestCase):
    @patch("ops.deploy.domain.socket.create_connection")
    def test_tls_uses_loopback_and_the_domain_for_sni(self, dial):
        context = Mock()
        conn = LocalHTTPS(18443, context)
        conn.connect()
        dial.assert_called_once_with(("127.0.0.1", 18443), 3)
        context.wrap_socket.assert_called_once_with(dial.return_value, server_hostname=DOMAIN)
        self.assertEqual(conn.host, DOMAIN)

    @patch("ops.deploy.domain.check_server")
    def test_missing_filing_fails_before_connecting(self, check):
        with self.assertRaises(ValueError):
            verify_domain("")
        check.assert_not_called()

    @patch("ops.deploy.domain.HTTPConnection")
    @patch("ops.deploy.domain.check_server")
    def test_rejects_redirect_that_drops_query(self, check, http):
        response = http.return_value.getresponse.return_value
        response.status = 308
        response.getheader.return_value = "https://wesleywang.top/rss.xml"
        with self.assertRaisesRegex(RuntimeError, "redirect"):
            verify_domain("test")
        self.assertEqual(check.call_args.args[1], "https://wesleywang.top")
        http.assert_called_once_with("127.0.0.1", 80, timeout=3)
        http.return_value.close.assert_called_once_with()
