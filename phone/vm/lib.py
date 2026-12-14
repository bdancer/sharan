"""In the container: our package source with a certificate that only the virtual phone trusts. SOURCE/<name> is what it serves, see use()."""

import functools
import http.server
import os
import ssl
import threading

SOURCE = "/tmp/source/"
WWW = "/tmp/www"


def use(name):
    if os.path.islink(WWW):
        os.unlink(WWW)
    os.symlink(SOURCE + name, WWW)


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def serve(name):
    use(name)
    server = http.server.ThreadingHTTPServer(("0.0.0.0", 443), functools.partial(Quiet, directory=WWW))
    c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    c.load_cert_chain("/w/ca/cert.pem", "/w/ca/key.pem")
    server.socket = c.wrap_socket(server.socket, server_side=True)
    threading.Thread(target=server.serve_forever, daemon=True).start()
