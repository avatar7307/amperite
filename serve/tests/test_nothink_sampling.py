"""A request that runs without thinking takes the no-think sampling defaults over the model file's, field by
field; a thinking request and the raw-completion path take the ordinary defaults."""
import threading
import unittest

from serve.engine.mock import MockEngine
from serve.models.qwen import Qwen
from serve.service import Service
from serve.util.text import ByteTokenizer

BASE = {"temperature": 1.0, "top_p": 0.95, "top_k": 20}
NOTHINK = {"temperature": 0.7, "top_p": 0.80, "presence_penalty": 1.5}


def service(nothink=NOTHINK):
    tok = ByteTokenizer()
    return Service(MockEngine(tok, "ok", max_context=4096), tok, Qwen().template("{{ x }}"), dialect=Qwen(),
                   sampling_defaults=BASE, nothink_sampling=nothink)


class NothinkDefaults(unittest.TestCase):
    def test_with_defaults(self):
        svc = service()
        self.assertEqual(svc.with_defaults(None), BASE)
        self.assertEqual(svc.with_defaults(None, thinking=False), {**BASE, **NOTHINK})

    def test_a_request_field_wins_over_the_nothink_default(self):
        svc = service()
        s = svc.with_defaults({"temperature": 0.5}, thinking=False)
        self.assertEqual((s["temperature"], s["top_p"], s["presence_penalty"]), (0.5, 0.80, 1.5))

    def test_a_greedy_request_takes_no_nothink_penalty(self):
        svc = service()
        s = svc.with_defaults({"temperature": 0}, thinking=False)
        self.assertEqual(s["temperature"], 0)
        self.assertNotIn("presence_penalty", s)
        self.assertEqual(s["top_p"], 0.80)

    def test_without_a_nothink_set_the_two_modes_agree(self):
        svc = service(nothink=None)
        self.assertEqual(svc.with_defaults(None, thinking=False), BASE)

    def sent(self, thinking, raw=False, sampling=None):
        svc = service()
        ids = svc.tok.encode("x")
        gen = svc.run_raw(ids, 4, sampling, threading.Event()) if raw else \
            svc.run(ids, thinking, None, 4, sampling, threading.Event())
        list(gen)
        return svc.engine.requests[-1][1]

    def test_a_non_thinking_run_sends_the_nothink_defaults(self):
        s = self.sent(False)
        self.assertEqual((s["temperature"], s["top_p"], s["top_k"], s["presence_penalty"]), (0.7, 0.80, 20, 1.5))

    def test_a_thinking_run_sends_the_ordinary_defaults(self):
        s = self.sent(True)
        self.assertEqual((s["temperature"], s["top_p"], s["top_k"]), (1.0, 0.95, 20))
        self.assertNotIn("presence_penalty", s)

    def test_the_raw_path_sends_the_ordinary_defaults(self):
        s = self.sent(False, raw=True)
        self.assertEqual((s["temperature"], s["top_p"], s["top_k"]), (1.0, 0.95, 20))
        self.assertNotIn("presence_penalty", s)


if __name__ == "__main__":
    unittest.main()
