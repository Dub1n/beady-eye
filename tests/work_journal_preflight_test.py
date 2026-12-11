"""Fail-closed contracts for the staged journal preflight."""

from __future__ import annotations

import json
import socket
import sys
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))

from work_journal_preflight import (  # noqa: E402
    Canary,
    PreflightError,
    WatchRoute,
    corroborate,
    hosted_receipt_matches,
    observe_canary,
    watch_lines,
)

CANARY = Canary("dun-trial", "Journal canary invented", "trial-writer", False)
HOSTED = Canary("dun-trial", "Journal canary invented", "", True)
EVENT = {
    "seq": 12, "op": "update", "issue_id": "dun-trial", "actor": "trial-writer",
    "issue": {"id": "dun-trial", "title": "Journal canary invented", "status": "open"},
}
WATCH_EVENT = {"line": "event", "event": EVENT}
ROW = {"line": "bead", "row": {"id": "dun-trial", "title": "Journal canary invented"}}
FRESH = {
    "line": "freshness", "project": "dunwich", "as_of": "2026-01-02T03:04:05Z",
    "events": "ok", "tracker": "ok", "lapsed": False, "protocol": 1,
    "reach": {"path": "/invented/dunwich", "environment_command": None},
}


class JournalPreflightTests(unittest.TestCase):
    def test_refuses_disabled_unreadable_or_wrong_route_socket_freshness(self) -> None:
        route = WatchRoute(
            Path("/invented/bdi"), Path("/invented/watch.sock"),
            Path("/invented/dunwich"), "dunwich", "dun-trial",
        )
        for changes in (
            {"events": "off"},
            {"events": {"unreadable": "failure"}},
            {"as_of": None},
            {"lapsed": True},
            {"reach": {"path": "/invented/ferry"}},
            {"project": "ferry"},
        ):
            sender, receiver = socket.socketpair()
            with self.subTest(changes=changes), sender, receiver:
                sender.sendall(json.dumps({**FRESH, **changes}).encode() + b"\n")
                with self.assertRaises(PreflightError):
                    next(watch_lines(receiver, route, time.monotonic() + 1))

    def test_requires_exact_post_baseline_event_not_just_a_changed_row(self) -> None:
        for frames, head in (
            ([ROW, FRESH], 11),
            ([WATCH_EVENT, ROW, FRESH], 12),
            ([{"line": "event", "event": {**EVENT, "actor": "other"}}, ROW, FRESH], 11),
            ([{"line": "event", "event": {**EVENT, "op": "create"}}, ROW, FRESH], 11),
        ):
            with self.subTest(frames=frames, head=head), self.assertRaises(PreflightError):
                observe_canary(iter(frames), CANARY, head)
        self.assertEqual(observe_canary(iter([WATCH_EVENT, ROW, FRESH]), CANARY, 11), EVENT)

    def test_requires_one_identical_source_record_not_a_replica_lookalike(self) -> None:
        other_payload = {**EVENT, "issue": {**EVENT["issue"], "status": "closed"}}
        for records in ((), ({**EVENT, "seq": 13},), (other_payload,), (EVENT, EVENT)):
            with self.subTest(records=records), self.assertRaises(PreflightError):
                corroborate(EVENT, records, CANARY)

    def test_hosted_actor_is_only_accepted_with_exact_root_attributed_receipt(self) -> None:
        hosted_event = {
            **EVENT, "actor": "omo:edit:12345678-1234-5678-9abc-def012345678",
        }
        frame = {"line": "event", "event": hosted_event}
        row = {"line": "bead", "row": {"id": HOSTED.bead, "title": HOSTED.title}}
        self.assertEqual(
            observe_canary(iter([frame, row, FRESH]), HOSTED, 11), hosted_event,
        )
        for actor in ("root", "", "omo:edit:not-a-uuid"):
            bad = {"line": "event", "event": {**hosted_event, "actor": actor}}
            with self.subTest(actor=actor), self.assertRaises(PreflightError):
                observe_canary(iter([bad, row, FRESH]), HOSTED, 11)

    def test_hosted_receipt_requires_exact_route_and_attribution(self) -> None:
        receipt = {
            "operation": "edit", "id": HOSTED.bead, "title": HOSTED.title,
            "tool": "beads_work", "writer": "root",
            "journalActor": "omo:edit:12345678-1234-5678-9abc-def012345678",
        }
        self.assertTrue(hosted_receipt_matches(receipt, HOSTED, {
            **EVENT, "actor": receipt["journalActor"],
        }))
        for changes in (
            {"operation": "create"}, {"id": "other"}, {"title": "other"},
            {"tool": "bd"}, {"writer": "child"},
            {"journalActor": "omo:edit:not-a-uuid"},
        ):
            with self.subTest(changes=changes):
                changed = {**receipt, **changes}
                self.assertFalse(hosted_receipt_matches(changed, HOSTED, EVENT))
