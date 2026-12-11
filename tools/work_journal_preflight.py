#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
# How to run: python3 tools/work_journal_preflight.py --help
"""Read-only, staged journal canary for a disposable Linux checkout route."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import secrets
import socket
import struct
import subprocess
import sys
import time
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import Final

from observe_work_pane_projection import Json

MAX_RECORDS: Final = 10_000
MAX_LINE: Final = 1 << 20
EDIT_ACTOR: Final = re.compile(
    r"omo:edit:[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}"
)


@dataclass(frozen=True, slots=True)
class PreflightError(Exception):
    reason: str

    def __str__(self) -> str:
        return self.reason


@dataclass(frozen=True, slots=True)
class WatchRoute:
    bdi: Path
    socket_path: Path
    tracker: Path
    project: str
    bead: str


@dataclass(frozen=True, slots=True)
class Canary:
    bead: str
    title: str
    actor: str
    hosted: bool

    def matches(self, event: Json) -> bool:
        match event:
            case {
                "op": "update", "issue_id": issue_id, "actor": str(actor),
                "issue": {"id": row_id, "title": title},
            }:
                return issue_id == row_id == self.bead and (
                    title == self.title and (
                        EDIT_ACTOR.fullmatch(actor) is not None
                        if self.hosted else actor == self.actor
                    )
                )
            case _:
                return False


def remaining(deadline: float) -> float:
    left = deadline - time.monotonic()
    if left <= 0:
        raise TimeoutError
    return left


def source(bd: Path, args: tuple[str, ...], deadline: float) -> bytes:
    result = subprocess.run(
        [str(bd), "--readonly", *args], stdin=subprocess.DEVNULL,
        capture_output=True, timeout=remaining(deadline), check=False,
    )
    # bd 1.3.4 can report a disabled journal on stderr with exit status zero.
    if result.returncode or result.stderr.strip():
        raise PreflightError(f"bd {args[0]} did not give a clean source read")
    return result.stdout


def sequence(event: Json) -> int:
    match event:
        case {"seq": int(seq), "op": str(op), "issue_id": str(issue_id)} if (
            type(seq) is int and seq > 0 and op and issue_id
        ):
            return seq
        case _:
            raise PreflightError("invalid journal event identity")


def tail(bd: Path, since: int, deadline: float) -> tuple[Json, ...]:
    raw = source(
        bd, ("events", "tail", "--since", str(since), "--limit", str(MAX_RECORDS + 1)),
        deadline,
    )
    lines = raw.splitlines()
    if len(lines) > MAX_RECORDS:
        raise PreflightError("source journal exceeded the disposable-trial record budget")
    records: list[Json] = []
    for expected, line in enumerate(lines, since + 1):
        record: Json = json.loads(line)
        if sequence(record) != expected:
            raise PreflightError("source journal sequence gap or reset")
        records.append(record)
    return tuple(records)


def event_bytes(event: Json) -> bytes:
    return json.dumps(event, sort_keys=True, separators=(",", ":")).encode()


def corroborate(watched: Json, records: tuple[Json, ...], canary: Canary) -> str:
    matches = [event_bytes(record) for record in records if canary.matches(record)]
    wire = event_bytes(watched)
    if matches != [wire]:
        raise PreflightError("live watch event does not match one exact source journal record")
    return hashlib.sha256(wire).hexdigest()


def hosted_receipt_matches(receipt: Json, canary: Canary, event: Json) -> bool:
    match receipt:
        case {
            "operation": "edit", "id": bead, "title": title,
            "tool": "beads_work", "writer": "root", "journalActor": str(actor),
        }:
            return (
                bead == canary.bead and title == canary.title
                and actor == event.get("actor")
                and EDIT_ACTOR.fullmatch(actor) is not None
            )
        case _:
            return False


def read_hosted_receipt(path: Path, deadline: float) -> Json:
    """Wait for atomic publication without excusing malformed receipts."""
    while True:
        remaining(deadline)
        try:
            return json.loads(path.read_text())
        except FileNotFoundError:
            time.sleep(min(0.05, remaining(deadline)))


def watch_lines(
    connection: socket.socket, route: WatchRoute, deadline: float,
) -> Iterator[Json]:
    pending = b""
    while True:
        connection.settimeout(remaining(deadline))
        chunk = connection.recv(65536)
        if not chunk:
            raise PreflightError("bdi watch disconnected")
        pending += chunk
        while b"\n" in pending:
            line, pending = pending.split(b"\n", 1)
            if len(line) > MAX_LINE:
                raise PreflightError("oversize watch line")
            message: Json = json.loads(line)
            match message:
                case {"line": "alive"}:
                    continue
                case {"line": "refused"}:
                    raise PreflightError("bdi watch refused the requested route")
                case {"line": "freshness", "project": project} if project == route.project:
                    match message:
                        case {
                            "events": "ok", "tracker": "ok", "lapsed": False,
                            "protocol": int(protocol), "as_of": str(as_of),
                            "reach": {"path": str(path)} as reach,
                        } if (
                            type(protocol) is int and protocol == 1 and as_of
                            and path == str(route.tracker) and "server" not in reach
                        ):
                            yield message
                        case _:
                            raise PreflightError("bdi watch freshness or checkout route mismatch")
                case {"line": "event" | "bead" | "gone", "project": project} if (
                    project == route.project
                ):
                    yield message
                case _:
                    raise PreflightError("unexpected bdi watch frame or wrong project")
        if len(pending) > MAX_LINE:
            raise PreflightError("oversize watch line")


def initial_watch(lines: Iterator[Json], canary: Canary, baseline_title: str) -> str:
    saw_row = False
    for line in lines:
        match line:
            case {"line": "bead", "row": {"id": bead, "title": title}} if (
                bead == canary.bead and title == baseline_title
            ):
                saw_row = True
            case {"line": "freshness", "as_of": str(as_of)} if saw_row:
                return as_of
            case _:
                raise PreflightError("bdi watch did not start with the source canary row")
    raise PreflightError("bdi watch ended before its baseline")


def observe_canary(lines: Iterator[Json], canary: Canary, head: int) -> Json:
    exact_event: Json = None
    saw_row = False
    for line in lines:
        match line:
            case {"line": "event", "event": event} if canary.matches(event):
                if exact_event is not None or sequence(event) <= head:
                    raise PreflightError("canary event was duplicated or not post-baseline")
                exact_event = event
            case {"line": "bead", "row": {"id": bead, "title": title}} if (
                bead == canary.bead and title == canary.title
            ):
                if exact_event is None:
                    raise PreflightError("canary row changed without a matching watch journal event")
                saw_row = True
            case {"line": "freshness"} if exact_event is not None and saw_row:
                return exact_event
            case {"line": "gone"}:
                raise PreflightError("canary disappeared from the live watch")
            case _:
                continue  # A producer vouch or other mutation is not canary evidence.
    raise PreflightError("bdi watch ended before the canary")


def run(
    route: WatchRoute, bd: Path, actor: str, seconds: int,
    hosted_receipt: Path | None,
) -> None:
    deadline = time.monotonic() + seconds
    canary = Canary(
        route.bead, f"Journal canary {secrets.token_hex(16)}", actor,
        hosted_receipt is not None,
    )
    row: Json = json.loads(source(bd, ("show", "--json", route.bead), deadline))
    match row:
        case [{"id": bead, "title": str(baseline_title)}] if bead == route.bead:
            pass
        case _:
            raise PreflightError("source did not resolve exactly the requested full canary ID")

    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as connection:
        connection.settimeout(remaining(deadline))
        connection.connect(str(route.socket_path))
        pid, uid, _ = struct.unpack(
            "3i", connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12),
        )
        if uid != os.getuid() or not route.bdi.samefile(f"/proc/{pid}/exe"):
            raise PreflightError("watch socket peer is not the selected bdi executable")
        connection.sendall(f"watch {route.project} {route.bead}\n".encode())
        lines = watch_lines(connection, route, deadline)
        as_of = initial_watch(lines, canary, baseline_title)
        baseline = tail(bd, 0, deadline)
        head = sequence(baseline[-1]) if baseline else 0
        print(json.dumps({
            "stage": "ready", "project": route.project, "bead": canary.bead,
            "title": canary.title, "actor": canary.actor if not canary.hosted else None,
            "baselineSeq": head,
            "watchPid": pid, "watchProtocol": 1, "watchEvents": "ok", "watchAsOf": as_of,
        }), flush=True)
        event = observe_canary(lines, canary, head)
        digest = corroborate(event, tail(bd, head, deadline), canary)
        receipt: Json = None
        if hosted_receipt is not None:
            receipt = read_hosted_receipt(hosted_receipt, deadline)
            if not hosted_receipt_matches(receipt, canary, event):
                raise PreflightError(
                    "hosted receipt must bind exact edit tool, ID, title and root writer attribution"
                )
        print(json.dumps({
            "stage": "passed", "project": route.project, "bead": canary.bead,
            "title": canary.title, "actor": event["actor"], "op": "update",
            "baselineSeq": head, "seq": sequence(event), "eventSha256": digest,
            "watchPid": pid, **({"hostedReceipt": str(hosted_receipt)} if receipt is not None else {}),
        }), flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("bdi", "bd", "socket", "tracker"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    for name in ("project", "bead"):
        parser.add_argument(f"--{name}", required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--actor", help="exact expected journal actor for direct CLI mode")
    mode.add_argument("--hosted-receipt", type=Path,
                      help="JSON receipt independently binding a hosted beads_work edit to root")
    parser.add_argument("--seconds", type=int, default=60, choices=range(1, 121), metavar="1..120")
    args = parser.parse_args()
    if not all(p.is_absolute() for p in (args.bdi, args.bd, args.socket, args.tracker)):
        parser.error("all paths must be absolute")
    if not all(re.fullmatch(r"[\w][\w.-]*", token) for token in (args.project, args.bead)):
        parser.error("project and bead must each be a single watch protocol token")
    if args.actor is not None and not args.actor.strip():
        parser.error("actor must be the expected nonempty journal actor")
    if args.hosted_receipt is not None and not args.hosted_receipt.is_absolute():
        parser.error("--hosted-receipt must be an absolute path")
    if "BD_EVENTS_JOURNAL" in os.environ:
        parser.error("unset BD_EVENTS_JOURNAL; this source read must not force journaling on")
    try:
        tracker = args.tracker.resolve(strict=True)
        if not (tracker / ".beads").is_dir():
            raise PreflightError("tracker must be an initialized disposable checkout")
        # Use precisely the operator-selected disposable checkout for bd discovery.
        os.chdir(tracker)
        route = WatchRoute(args.bdi, args.socket, tracker, args.project, args.bead)
        run(route, args.bd, args.actor or "", args.seconds, args.hosted_receipt)
    except (subprocess.TimeoutExpired, TimeoutError):
        print(
            "journal preflight failed: timed out waiting for source or live watch evidence",
            file=sys.stderr,
        )
        return 1
    except (PreflightError, OSError, ValueError) as exc:
        print(f"journal preflight failed: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
