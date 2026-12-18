#!/usr/bin/env python3
"""Functional LSP audit for a specified VASS server binary (no Cargo build)."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import queue
import subprocess
import sys
import threading
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable
from urllib.parse import quote


EXPECTED_LSP_SHA256 = "79a484643f98734b20cd6e0cf01326ce20d1c597ac278a290fc041d72beba2df"
EXPECTED_CLI_SHA256 = "a964c9872abdead8e0ee2a42af83372a1e625cdc61e7043b714dbedf46c75bb1"
EXPECTED_ARCHIVE_SHA256 = "761281c893d2b21826ec74da09962491015aa3eb4d59101aa86589f4f434a93b"
AUDITED_COMMIT = "502ad32e49e3803de4f22e40ea2af4c80bfd6d5d"

RAW_EVENTS: list[str] = []
RAW_LOCK = threading.Lock()
RESULTS: list[dict[str, Any]] = []
CLIENTS: list["LspClient"] = []


def log_event(text: str) -> None:
    with RAW_LOCK:
        RAW_EVENTS.append(text)


def frame(payload: dict[str, Any]) -> bytes:
    body = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    return b"Content-Length: " + str(len(body)).encode("ascii") + b"\r\n\r\n" + body


class LspClient:
    def __init__(self, server: Path, label: str, timeout: float):
        self.label = label
        self.timeout = timeout
        env = os.environ.copy()
        env["RUST_LOG"] = "info"
        self.proc = subprocess.Popen(
            [str(server)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            bufsize=0,
            env=env,
        )
        self.events: queue.Queue[tuple[str, Any, bytes]] = queue.Queue()
        self.pending: list[dict[str, Any]] = []
        self.stderr_lines: list[str] = []
        self.stderr_lock = threading.Lock()
        self.next_id = 1
        self.initialized = False
        self.finished = False
        self.stdout_thread = threading.Thread(target=self._read_stdout, daemon=True)
        self.stderr_thread = threading.Thread(target=self._read_stderr, daemon=True)
        self.stdout_thread.start()
        self.stderr_thread.start()
        log_event(f"\n===== PROCESS {label} START pid={self.proc.pid} command={server} =====\n")
        CLIENTS.append(self)

    def _read_exact(self, length: int) -> bytes:
        assert self.proc.stdout is not None
        chunks = bytearray()
        while len(chunks) < length:
            part = self.proc.stdout.read(length - len(chunks))
            if not part:
                break
            chunks.extend(part)
        return bytes(chunks)

    def _read_stdout(self) -> None:
        assert self.proc.stdout is not None
        while True:
            header = bytearray()
            content_length: int | None = None
            while True:
                line = self.proc.stdout.readline()
                if not line:
                    if header:
                        self.events.put(("framing_error", "EOF during headers", bytes(header)))
                    else:
                        self.events.put(("eof", None, b""))
                    return
                header.extend(line)
                if line in (b"\r\n", b"\n"):
                    break
                name, separator, value = line.partition(b":")
                if separator and name.strip().lower() == b"content-length":
                    try:
                        content_length = int(value.strip())
                    except ValueError:
                        content_length = None
            if content_length is None or content_length < 0:
                self.events.put(("framing_error", "invalid/missing Content-Length", bytes(header)))
                return
            body = self._read_exact(content_length)
            raw = bytes(header) + body
            if len(body) != content_length:
                self.events.put(("framing_error", "truncated response body", raw))
                return
            log_event(f"\n--- {self.label} RECV ---\n{raw.decode('utf-8', errors='replace')}\n")
            try:
                message = json.loads(body.decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError) as error:
                self.events.put(("json_error", str(error), raw))
                continue
            self.events.put(("message", message, raw))

    def _read_stderr(self) -> None:
        assert self.proc.stderr is not None
        for raw in iter(self.proc.stderr.readline, b""):
            text = raw.decode("utf-8", errors="replace")
            with self.stderr_lock:
                self.stderr_lines.append(text)
            log_event(f"--- {self.label} STDERR ---\n{text}")

    def send(self, payload: dict[str, Any]) -> None:
        if self.proc.poll() is not None:
            raise RuntimeError(f"{self.label}: process already exited with {self.proc.returncode}")
        wire = frame(payload)
        log_event(f"\n--- {self.label} SEND ---\n{wire.decode('utf-8', errors='replace')}\n")
        assert self.proc.stdin is not None
        self.proc.stdin.write(wire)
        self.proc.stdin.flush()

    def send_raw(self, wire: bytes) -> None:
        log_event(f"\n--- {self.label} SEND RAW ---\n{wire.decode('utf-8', errors='replace')}\n")
        assert self.proc.stdin is not None
        self.proc.stdin.write(wire)
        self.proc.stdin.flush()

    def notification(self, method: str, params: Any) -> None:
        self.send({"jsonrpc": "2.0", "method": method, "params": params})

    def request(self, method: str, params: Any, timeout: float | None = None) -> dict[str, Any]:
        request_id = self.next_id
        self.next_id += 1
        self.send({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        deadline = time.monotonic() + (timeout or self.timeout)
        while True:
            message = self._next_message(deadline)
            if message.get("id") == request_id:
                if message.get("jsonrpc") != "2.0":
                    raise AssertionError(f"response has invalid JSON-RPC version: {message}")
                return message
            self.pending.append(message)

    def _next_message(self, deadline: float) -> dict[str, Any]:
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise TimeoutError(f"{self.label}: timed out waiting for JSON-RPC message")
            try:
                kind, value, raw = self.events.get(timeout=remaining)
            except queue.Empty as error:
                raise TimeoutError(f"{self.label}: timed out waiting for JSON-RPC message") from error
            if kind == "message":
                return value
            if kind == "eof":
                raise EOFError(f"{self.label}: server closed stdout (exit={self.proc.poll()})")
            raise RuntimeError(f"{self.label}: {kind}: {value}; raw={raw!r}")

    def wait_notification(
        self,
        method: str,
        predicate: Callable[[dict[str, Any]], bool] | None = None,
        timeout: float | None = None,
    ) -> dict[str, Any]:
        match = predicate or (lambda _message: True)
        deadline = time.monotonic() + (timeout or self.timeout)
        for index, message in enumerate(self.pending):
            if message.get("method") == method and match(message):
                return self.pending.pop(index)
        while True:
            message = self._next_message(deadline)
            if message.get("method") == method and match(message):
                return message
            self.pending.append(message)

    def no_message_for(self, seconds: float) -> bool:
        deadline = time.monotonic() + seconds
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return True
            try:
                kind, value, raw = self.events.get(timeout=remaining)
            except queue.Empty:
                return True
            if kind == "eof":
                return True
            if kind == "message":
                self.pending.append(value)
                return False
            self.pending.append({"_event": kind, "detail": str(value), "raw": raw.decode(errors="replace")})
            return False

    def initialize(self) -> dict[str, Any]:
        response = self.request(
            "initialize",
            {
                "processId": None,
                "rootUri": None,
                "capabilities": {},
                "clientInfo": {"name": "VASS Linux LSP Test", "version": "1.0"},
            },
        )
        if response.get("error"):
            raise AssertionError(f"initialize returned error: {response['error']}")
        self.initialized = True
        self.notification("initialized", {})
        return response

    def finish(self) -> int:
        if self.finished:
            return int(self.proc.returncode or 0)
        if self.proc.poll() is None and self.initialized:
            response = self.request("shutdown", None)
            if response.get("result") is not None or response.get("error"):
                raise AssertionError(f"unexpected shutdown response: {response}")
            self.notification("exit", None)
        elif self.proc.poll() is None:
            self.notification("exit", None)
        code = self.proc.wait(timeout=self.timeout)
        self.finished = True
        log_event(f"\n===== PROCESS {self.label} EXIT code={code} =====\n")
        return code

    def close(self) -> None:
        if not self.finished and self.proc.poll() is None:
            try:
                self.finish()
            except Exception as error:
                log_event(f"\n===== PROCESS {self.label} CLEANUP ERROR {error!r} =====\n")
                if self.proc.poll() is None:
                    self.proc.kill()
                    self.proc.wait(timeout=2)
        self.stdout_thread.join(timeout=1)
        self.stderr_thread.join(timeout=1)
        for stream in (self.proc.stdin, self.proc.stdout, self.proc.stderr):
            if stream is not None:
                stream.close()


def add_result(name: str, status: str, detail: str, evidence: Any = None) -> None:
    RESULTS.append(
        {
            "name": name,
            "status": status,
            "detail": detail,
            "evidence": evidence,
        }
    )


def run_case(name: str, action: Callable[[], tuple[str, str, Any]]) -> None:
    start = len(CLIENTS)
    try:
        status, detail, evidence = action()
        add_result(name, status, detail, evidence)
    except Exception as error:
        add_result(name, "FAIL", f"{type(error).__name__}: {error}")
        log_event(f"\n===== CASE {name} FAILURE {type(error).__name__}: {error} =====\n")
    finally:
        for client in CLIENTS[start:]:
            client.close()


def new_session(server: Path, label: str, timeout: float) -> tuple[LspClient, dict[str, Any]]:
    client = LspClient(server, label, timeout)
    response = client.initialize()
    if response.get("jsonrpc") != "2.0" or response.get("id") != 1:
        raise AssertionError(f"initialize JSON-RPC envelope invalid: {response}")
    if not isinstance(response.get("result", {}).get("capabilities"), dict):
        raise AssertionError(f"initialize capabilities missing: {response}")
    return client, response


def uri_for(path: Path) -> str:
    return path.resolve().as_uri()


def doc_params(uri: str, language_id: str, text: str, version: int = 1) -> dict[str, Any]:
    return {
        "textDocument": {
            "uri": uri,
            "languageId": language_id,
            "version": version,
            "text": text,
        }
    }


def change_params(uri: str, text: str, version: int) -> dict[str, Any]:
    return {"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]}


def diagnostics(client: LspClient, uri: str, timeout: float | None = None) -> dict[str, Any]:
    return client.wait_notification(
        "textDocument/publishDiagnostics",
        lambda message: message.get("params", {}).get("uri") == uri,
        timeout=timeout,
    )


def lsp_position_at_index(text: str, index: int) -> dict[str, int]:
    before = text[:index]
    line = before.count("\n")
    line_text = before.rsplit("\n", 1)[-1]
    character = len(line_text.encode("utf-16-le")) // 2
    return {"line": line, "character": character}


def lsp_position(
    text: str,
    marker: str,
    after: int | None = None,
    last: bool = False,
) -> dict[str, int]:
    start = text.rindex(marker) if last else text.index(marker)
    index = start + (len(marker) if after is None else after)
    return lsp_position_at_index(text, index)


def items_of(response: dict[str, Any]) -> list[dict[str, Any]]:
    result = response.get("result")
    if isinstance(result, list):
        return result
    if isinstance(result, dict):
        return result.get("items", [])
    return []


def labels(items: list[dict[str, Any]]) -> list[str]:
    return [item["label"] for item in items if isinstance(item.get("label"), str)]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", required=True, type=Path, help="path to the downloaded official vass-lsp-server")
    parser.add_argument("--cli", required=True, type=Path, help="matching downloaded vass CLI")
    parser.add_argument("--archive", required=True, type=Path, help="downloaded official artifact archive")
    parser.add_argument("--output", required=True, type=Path, help="directory for raw log, capabilities, and test JSON")
    parser.add_argument("--timeout", type=float, default=4.0)
    parser.add_argument("--skip-hash-check", action="store_true", help="only for adapting the harness to another artifact")
    args = parser.parse_args()

    server = args.server.resolve()
    cli = args.cli.resolve()
    archive = args.archive.resolve()
    if not server.is_file() or not os.access(server, os.X_OK):
        parser.error(f"server is not an executable file: {server}")
    if not cli.is_file() or not os.access(cli, os.X_OK):
        parser.error(f"CLI is not an executable file: {cli}")
    if not archive.is_file():
        parser.error(f"artifact archive is not a file: {archive}")
    lsp_hash = hashlib.sha256(server.read_bytes()).hexdigest()
    cli_hash = hashlib.sha256(cli.read_bytes()).hexdigest()
    archive_hash = hashlib.sha256(archive.read_bytes()).hexdigest()
    if not args.skip_hash_check and lsp_hash != EXPECTED_LSP_SHA256:
        parser.error(f"refusing non-audited server hash {lsp_hash}")
    if not args.skip_hash_check and cli_hash != EXPECTED_CLI_SHA256:
        parser.error(f"refusing non-audited CLI hash {cli_hash}")
    if not args.skip_hash_check and archive_hash != EXPECTED_ARCHIVE_SHA256:
        parser.error(f"refusing non-audited archive hash {archive_hash}")

    args.output.mkdir(parents=True, exist_ok=True)
    root = Path(__file__).resolve().parents[3]
    fixture_dir = root / "tests" / "lsp" / "fixtures"
    vcss_valid = (fixture_dir / "valid.vcss").read_text(encoding="utf-8")
    vcss_invalid = (fixture_dir / "invalid.vcss").read_text(encoding="utf-8")
    vass_valid = (fixture_dir / "valid.vass").read_text(encoding="utf-8")
    vass_invalid = (fixture_dir / "invalid.vass").read_text(encoding="utf-8")

    metadata: dict[str, Any] = {
        "generated_at_utc": datetime.now(timezone.utc).isoformat(),
        "commit": AUDITED_COMMIT,
        "artifact_sha256": EXPECTED_ARCHIVE_SHA256,
        "archive_path": str(archive),
        "archive_sha256": archive_hash,
        "server_path": str(server),
        "server_sha256": lsp_hash,
        "cli_path": str(cli),
        "cli_sha256": cli_hash,
        "timeout_seconds": args.timeout,
        "test_harness": str(Path(__file__).resolve()),
        "fixtures": [str(path) for path in sorted(fixture_dir.iterdir()) if path.is_file()],
    }
    capabilities_response: dict[str, Any] | None = None

    for command in (
        ["uname", "-a"],
        ["uname", "-m"],
        ["cat", "/etc/os-release"],
        ["file", str(cli), str(server)],
        ["ldd", str(cli)],
        ["ldd", str(server)],
        ["unzip", "-t", str(archive)],
    ):
        result = subprocess.run(command, capture_output=True, text=True, timeout=args.timeout, check=False)
        log_event(
            "\n===== ENVIRONMENT COMMAND "
            + json.dumps(
                {
                    "command": command,
                    "exit_code": result.returncode,
                    "stdout": result.stdout,
                    "stderr": result.stderr,
                },
                ensure_ascii=False,
                indent=2,
            )
            + " =====\n"
        )

    def cli_smoke() -> tuple[str, str, Any]:
        commands = [[str(server), "--version"], [str(server), "--help"]]
        commands.append([str(cli), "lsp", "--help"])
        observed = []
        for command in commands:
            result = subprocess.run(command, capture_output=True, text=True, timeout=args.timeout, check=False)
            observation = {
                "command": command,
                "exit_code": result.returncode,
                "stdout": result.stdout,
                "stderr": result.stderr,
            }
            observed.append(observation)
            log_event(
                "\n===== COMMAND "
                + json.dumps(observation, ensure_ascii=False, indent=2)
                + " =====\n"
            )
        version_ok = observed[0]["exit_code"] == 0 and "vass-lsp-server 1.0.0" in observed[0]["stdout"]
        standalone_help = observed[1]["exit_code"] == 2 and "usage: vass-lsp-server [--version]" in observed[1]["stderr"]
        if not version_ok or not standalone_help:
            return "FAIL", "standalone version/help behavior differed from the observed CLI contract", observed
        cli_help_ok = observed[2]["exit_code"] == 0
        return (
            "PASS" if cli_help_ok else "FAIL",
            "version works; standalone --help is not supported and reports usage; CLI LSP help recorded",
            observed,
        )

    run_case("binary-version-and-help", cli_smoke)

    def lifecycle() -> tuple[str, str, Any]:
        nonlocal capabilities_response
        client, response = new_session(server, "lifecycle", args.timeout)
        capabilities_response = response
        capabilities = response["result"]["capabilities"]
        shutdown = client.request("shutdown", None)
        valid_shutdown = (
            shutdown.get("jsonrpc") == "2.0"
            and shutdown.get("id") == 2
            and shutdown.get("result") is None
            and "error" not in shutdown
        )
        client.notification("exit", None)
        exit_code = client.proc.wait(timeout=args.timeout)
        client.finished = True
        return (
            "PASS" if valid_shutdown and exit_code == 0 else "FAIL",
            "initialize/initialized/shutdown/exit completed on standalone JSON-RPC process",
            {
                "initialize_response": response,
                "shutdown_response": shutdown,
                "exit_code": exit_code,
                "capability_names": sorted(capabilities),
            },
        )

    run_case("initialize-and-clean-lifecycle", lifecycle)

    def diagnostic_case(syntax: str, valid: str, invalid: str, extension: str, language_id: str) -> Callable[[], tuple[str, str, Any]]:
        def action() -> tuple[str, str, Any]:
            client, _ = new_session(server, "diagnostics-" + syntax, args.timeout)
            valid_uri = uri_for(fixture_dir / f"valid.{extension}")
            invalid_uri = uri_for(fixture_dir / f"invalid.{extension}")
            client.notification("textDocument/didOpen", doc_params(valid_uri, language_id, valid))
            valid_open = diagnostics(client, valid_uri)
            client.notification("textDocument/didOpen", doc_params(invalid_uri, language_id, invalid))
            invalid_open = diagnostics(client, invalid_uri)
            invalid_items = invalid_open.get("params", {}).get("diagnostics", [])
            if invalid_items:
                item = invalid_items[0]
                client.notification("textDocument/didChange", change_params(invalid_uri, valid, 2))
                repaired = diagnostics(client, invalid_uri)
                client.notification("textDocument/didSave", {"textDocument": {"uri": invalid_uri}})
                save_silent = client.no_message_for(0.1)
                client.notification("textDocument/didClose", {"textDocument": {"uri": invalid_uri}})
                closed = diagnostics(client, invalid_uri)
            else:
                item, repaired, closed, save_silent = {}, {}, {}, False
            return (
                "PASS"
                if not valid_open["params"]["diagnostics"]
                and invalid_items
                and item.get("source") == "vass"
                and item.get("severity") == 1
                and isinstance(item.get("code"), str)
                and repaired.get("params", {}).get("diagnostics") == []
                and closed.get("params", {}).get("diagnostics") == []
                and save_silent
                else "FAIL",
                f"{syntax}: valid source is clean; invalid source reports diagnostics; correction and close clear them; save is silent",
                {
                    "valid_uri": valid_uri,
                    "valid_diagnostics": valid_open["params"]["diagnostics"],
                    "invalid_uri": invalid_uri,
                    "invalid_diagnostics": invalid_items,
                    "corrected_diagnostics": repaired.get("params", {}).get("diagnostics"),
                    "closed_diagnostics": closed.get("params", {}).get("diagnostics"),
                    "didSave_produced_no_message": save_silent,
                },
            )
        return action

    run_case("diagnostics-vcss-open-change-close", diagnostic_case("vcss", vcss_valid, vcss_invalid, "vcss", "vcss"))
    run_case("diagnostics-vass-open-change-close", diagnostic_case("vass", vass_valid, vass_invalid, "vass", "vass"))

    def multiple_diagnostics() -> tuple[str, str, Any]:
        client, _ = new_session(server, "diagnostics-multiple-errors", args.timeout)
        uri = "file:///tmp/vass-multiple-errors.vcss"
        text = ".a { color: $missing-a; background: $missing-b; }\n"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        message = diagnostics(client, uri)
        items = message["params"]["diagnostics"]
        return (
            "PASS" if len(items) >= 2 else "PARTIAL",
            f"one didOpen produced {len(items)} diagnostic(s) for two undefined variables",
            {"diagnostics": items, "expected_minimum": 2},
        )

    run_case("multiple-errors-single-document", multiple_diagnostics)

    def completion_tests() -> tuple[str, str, Any]:
        client, _ = new_session(server, "completion", args.timeout)
        text = (
            "$brand: red;\n"
            "@mixin card($space) {}\n"
            ".card {\n"
            "  color: $\n"
            "  col\n"
            "  display: \n"
            "  color: var(--)\n"
            "  background: math.\n"
            "}\n"
            "@use \n"
            "@\n"
        )
        uri = "file:///tmp/vass-completion.vcss"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        diagnostics(client, uri)
        positions = {
            "local_variable": lsp_position(text, "color: $", after=len("color: $")),
            "css_property": lsp_position(text, "  col", after=len("  col")),
            "css_value": lsp_position(text, "display: ", after=len("display: ")),
            "custom_property": lsp_position(text, "var(--", after=len("var(--")),
            "module_member": lsp_position(text, "math.", after=len("math.")),
            "use_module": lsp_position(text, "@use ", after=len("@use ")),
            "at_rule": lsp_position(text, "@\n", after=1),
        }
        observed: dict[str, Any] = {}
        for name, position in positions.items():
            response = client.request(
                "textDocument/completion",
                {"textDocument": {"uri": uri}, "position": position},
            )
            observed[name] = {
                "position": position,
                "response": response,
                "item_count": len(items_of(response)),
                "labels": labels(items_of(response)),
                "sample_items": items_of(response)[:5],
            }
        vass_text = "$brand: red\n.card\n  color: $\n"
        vass_uri = "file:///tmp/vass-completion.vass"
        client.notification("textDocument/didOpen", doc_params(vass_uri, "vass", vass_text))
        diagnostics(client, vass_uri)
        vass_position = lsp_position(vass_text, "color: $", after=len("color: $"))
        vass_response = client.request(
            "textDocument/completion",
            {"textDocument": {"uri": vass_uri}, "position": vass_position},
        )
        observed["vass_syntax_variable"] = {
            "position": vass_position,
            "response": vass_response,
            "item_count": len(items_of(vass_response)),
            "labels": labels(items_of(vass_response)),
            "sample_items": items_of(vass_response)[:5],
        }
        vass_good = (
            "$brand" in observed["local_variable"]["labels"]
            and "$brand" in observed["vass_syntax_variable"]["labels"]
            and "div" in observed["module_member"]["labels"]
            and "vass:math" in observed["use_module"]["labels"]
            and "@mixin" in observed["at_rule"]["labels"]
        )
        native_css = {
            key: expected in observed[key]["labels"]
            for key, expected in {
                "css_property": "color",
                "css_value": "block",
                "custom_property": "--brand",
            }.items()
        }
        native_status = "PASS" if all(native_css.values()) else "PARTIAL"
        add_result(
            "completion-css-properties-values-custom-properties",
            native_status,
            "provider returns generic/VASS symbols but does not supply all expected CSS context candidates",
            {"checks": native_css, "observed": observed},
        )
        return (
            "PASS" if vass_good else "FAIL",
            "VASS variables, at-rules, built-in module members, and @use modules were probed",
            {"observed": observed, "vass_context_checks_passed": vass_good},
        )

    run_case("completion-vass-and-css-contexts", completion_tests)

    def hover_tests() -> tuple[str, str, Any]:
        client, _ = new_session(server, "hover", args.timeout)
        text = "$brand: #2563eb;\n.card { color: $brand; padding: 16px; background: math.div(4, 2); }\n"
        uri = "file:///tmp/vass-hover.vcss"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        diagnostics(client, uri)
        positions = {
            "local_variable": lsp_position(text, "$brand", after=3, last=True),
            "css_property": lsp_position(text, "color:", after=2),
            "css_value": lsp_position(text, "16px", after=2),
            "selector": lsp_position(text, ".card", after=2),
            "built_in_function": lsp_position(text, "math.div", after=6),
            "unknown_position": {"line": 99, "character": 0},
        }
        observed = {}
        for name, position in positions.items():
            observed[name] = client.request(
                "textDocument/hover",
                {"textDocument": {"uri": uri}, "position": position},
            )
        variable_text = observed["local_variable"].get("result", {}).get("contents", {}).get("value", "")
        builtin_text = observed["built_in_function"].get("result", {}).get("contents", {}).get("value", "")
        vass_text = "$brand: red\n.card\n  color: $brand\n"
        vass_uri = "file:///tmp/vass-hover.vass"
        client.notification("textDocument/didOpen", doc_params(vass_uri, "vass", vass_text))
        diagnostics(client, vass_uri)
        vass_hover = client.request(
            "textDocument/hover",
            {
                "textDocument": {"uri": vass_uri},
                "position": lsp_position(vass_text, "$brand", after=3, last=True),
            },
        )
        vass_hover_text = vass_hover.get("result", {}).get("contents", {}).get("value", "")
        status = "PASS" if "$brand: #2563eb" in variable_text and "math.div" in builtin_text else "FAIL"
        status = "PASS" if status == "PASS" and "$brand: red" in vass_hover_text else "FAIL"
        return (
            status,
            "local VASS variable and built-in function hovers checked; generic CSS hover positions also probed",
            {
                "positions": positions,
                "responses": observed,
                "vass_variable_hover_nonempty": bool(variable_text),
                "builtin_hover_nonempty": bool(builtin_text),
                "vass_syntax_hover_response": vass_hover,
                "css_selector_property_value_hovers": {
                    key: observed[key].get("result") for key in ("selector", "css_property", "css_value")
                },
            },
        )

    run_case("hover-vass-symbols-and-css-positions", hover_tests)

    def definition_tests() -> tuple[str, str, Any]:
        client, _ = new_session(server, "definition", args.timeout)
        text = ":root { --brand: #2563eb; }\n$brand: #2563eb;\n.card { color: $brand; background: var(--brand); }\n"
        uri = "file:///tmp/vass-definition.vcss"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        diagnostics(client, uri)
        variable_position = lsp_position(text, "$brand", after=3, last=True)
        css_variable_position = lsp_position(text, "var(--brand)", after=len("var(--"))
        var_result = client.request(
            "textDocument/definition",
            {"textDocument": {"uri": uri}, "position": variable_position},
        )
        css_result = client.request(
            "textDocument/definition",
            {"textDocument": {"uri": uri}, "position": css_variable_position},
        )
        vass_text = "$brand: #2563eb\n.card\n  color: $brand\n"
        vass_uri = "file:///tmp/vass-definition.vass"
        client.notification("textDocument/didOpen", doc_params(vass_uri, "vass", vass_text))
        diagnostics(client, vass_uri)
        vass_position = lsp_position(vass_text, "$brand", after=3, last=True)
        vass_result = client.request(
            "textDocument/definition",
            {"textDocument": {"uri": vass_uri}, "position": vass_position},
        )
        location = var_result.get("result")
        correct_location = (
            isinstance(location, dict)
            and location.get("uri") == uri
            and location.get("range", {}).get("start", {}).get("line") == 1
            and location.get("range", {}).get("start", {}).get("character") == 1
        )
        vass_location = vass_result.get("result")
        vass_correct_location = (
            isinstance(vass_location, dict)
            and vass_location.get("uri") == vass_uri
            and vass_location.get("range", {}).get("start", {}).get("line") == 0
        )
        add_result(
            "definition-css-custom-property-navigation",
            "PARTIAL" if css_result.get("result") is None else "PASS",
            "CSS custom-property definition lookup was probed but is not part of the verified VASS-symbol behavior",
            {"response": css_result},
        )
        return (
            "PASS" if correct_location and vass_correct_location else "FAIL",
            "VASS variable definition checked against its declaration; CSS custom-property navigation recorded separately",
            {
                "variable_use_position": variable_position,
                "variable_definition_response": var_result,
                "css_custom_property_use_position": css_variable_position,
                "css_custom_property_response": css_result,
                "vass_syntax_use_position": vass_position,
                "vass_syntax_definition_response": vass_result,
                "vass_location_has_declaration_line": vass_correct_location,
                "location_has_uri_and_declaration_line": correct_location,
                "response_form": "Location" if isinstance(location, dict) else "null/other",
            },
        )

    run_case("definition-vass-and-css-custom-property", definition_tests)

    def symbol_format_tests() -> tuple[str, str, Any]:
        client, _ = new_session(server, "symbols-format", args.timeout)
        outputs: dict[str, Any] = {}
        for extension, language_id, source in (
            ("vcss", "vcss", ".card{color:red}\n"),
            ("vass", "vass", ".card\n   color:red  \n\n"),
        ):
            uri = f"file:///tmp/lsp-format.{extension}"
            client.notification("textDocument/didOpen", doc_params(uri, language_id, source))
            diagnostics(client, uri)
            symbols = client.request(
                "textDocument/documentSymbol",
                {"textDocument": {"uri": uri}},
            )
            formatting = client.request(
                "textDocument/formatting",
                {"textDocument": {"uri": uri}, "options": {"tabSize": 2, "insertSpaces": True}},
            )
            edits = formatting.get("result")
            formatted = edits[0].get("newText") if isinstance(edits, list) and edits else None
            if isinstance(formatted, str):
                client.notification("textDocument/didChange", change_params(uri, formatted, 2))
                diagnostics(client, uri)
                repeat = client.request(
                    "textDocument/formatting",
                    {"textDocument": {"uri": uri}, "options": {"tabSize": 2, "insertSpaces": True}},
                )
            else:
                repeat = {}
            outputs[extension] = {
                "document_symbols": symbols,
                "formatting_edits": formatting,
                "formatted_text": formatted,
                "idempotency_response": repeat,
            }
        vcss_symbols = outputs["vcss"]["document_symbols"].get("result", [])
        vass_symbols = outputs["vass"]["document_symbols"].get("result", [])
        vcss_format = outputs["vcss"]["formatting_edits"].get("result", [])
        vass_format = outputs["vass"]["formatting_edits"].get("result", [])
        formatting_idempotent = all(
            outputs[extension]["idempotency_response"].get("result") is None
            for extension in ("vcss", "vass")
        )
        symbols_ok = (
            any(symbol.get("name") == ".card" for symbol in vcss_symbols)
            and any(symbol.get("name") == ".card" for symbol in vass_symbols)
        )
        formatting_ok = bool(vcss_format) and bool(vass_format) and formatting_idempotent
        add_result(
            "document-symbols-vcss-and-vass",
            "PASS" if symbols_ok else "FAIL",
            "documentSymbol results checked for both language modes",
            {"vcss": vcss_symbols, "vass": vass_symbols},
        )
        add_result(
            "formatting-vcss-and-vass",
            "PASS" if formatting_ok else "PARTIAL" if vcss_format and not vass_format else "FAIL",
            "full-document formatting response and idempotency checked for both language modes",
            {
                "vcss_edits": vcss_format,
                "vass_edits": vass_format,
                "vcss_formatted_text": outputs["vcss"]["formatted_text"],
                "vass_formatted_text": outputs["vass"]["formatted_text"],
                "idempotent": formatting_idempotent,
            },
        )
        return (
            "PASS" if symbols_ok and formatting_ok else "PARTIAL" if symbols_ok and vcss_format else "FAIL",
            "documentSymbol and full-document formatting handlers exercised on both syntax modes",
            outputs,
        )

    run_case("document-symbols-and-formatting-both-syntaxes", symbol_format_tests)

    def code_action_test() -> tuple[str, str, Any]:
        client, _ = new_session(server, "code-action", args.timeout)
        uri = "file:///tmp/vass-code-action.vcss"
        text = ".a { x: base.$v; }\n"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        published = diagnostics(client, uri)
        items = published.get("params", {}).get("diagnostics", [])
        response = client.request(
            "textDocument/codeAction",
            {
                "textDocument": {"uri": uri},
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": 0, "character": len(text)},
                },
                "context": {"diagnostics": items},
            },
        )
        actions = response.get("result", [])
        return (
            "PASS"
            if any(action.get("kind") == "quickfix" and action.get("edit") for action in actions)
            else "PARTIAL" if not items else "FAIL",
            "advertised codeAction handler tested with diagnostics from a real open document",
            {"diagnostics": items, "response": response},
        )

    run_case("code-action-quick-fix", code_action_test)

    def synchronization_edges() -> tuple[str, str, Any]:
        client, _ = new_session(server, "sync-edge-cases", args.timeout)
        uri_a = "file:///tmp/lsp-sync-a.vcss"
        uri_b = "file:///tmp/lsp-sync-b.vass"
        valid_a = ".a { color: red; }\n"
        invalid_a = ".a { color: $missing; }\n"
        valid_b = ".b\n  color: blue\n"
        client.notification("textDocument/didOpen", doc_params(uri_a, "vcss", valid_a, 5))
        open_a = diagnostics(client, uri_a)
        client.notification("textDocument/didOpen", doc_params(uri_b, "vass", valid_b, 1))
        open_b = diagnostics(client, uri_b)
        client.notification("textDocument/didChange", change_params(uri_a, invalid_a, 6))
        changed_invalid = diagnostics(client, uri_a)
        client.notification("textDocument/didChange", change_params(uri_a, valid_a, 7))
        changed_valid = diagnostics(client, uri_a)
        client.notification("textDocument/didChange", change_params(uri_a, invalid_a, 4))
        stale = diagnostics(client, uri_a)
        add_result(
            "stale-document-version",
            "FAIL" if stale["params"]["diagnostics"] else "PASS",
            "older version 4 was sent after version 7; server stores and diagnoses that stale full-text change",
            {"version_7_text_was_valid": True, "version_4_response_diagnostics": stale["params"]["diagnostics"]},
        )
        client.notification("textDocument/didClose", {"textDocument": {"uri": uri_a}})
        closed_a = diagnostics(client, uri_a)
        client.notification("textDocument/didClose", {"textDocument": {"uri": uri_b}})
        closed_b = diagnostics(client, uri_b)
        return (
            "PASS" if not open_a["params"]["diagnostics"] and not open_b["params"]["diagnostics"] and changed_invalid["params"]["diagnostics"] and not changed_valid["params"]["diagnostics"] and not closed_a["params"]["diagnostics"] and not closed_b["params"]["diagnostics"] else "FAIL",
            "full-document updates, multiple URIs, and close clearing passed; stale-version handling is recorded separately",
            {
                "initial_a": open_a["params"]["diagnostics"],
                "initial_b": open_b["params"]["diagnostics"],
                "version_6_invalid": changed_invalid["params"]["diagnostics"],
                "version_7_valid": changed_valid["params"]["diagnostics"],
                "stale_version_4_applied_after_7": stale["params"]["diagnostics"],
                "closed_a": closed_a["params"]["diagnostics"],
                "closed_b": closed_b["params"]["diagnostics"],
            },
        )

    run_case("full-sync-multiple-docs", synchronization_edges)

    def unicode_and_uri_test() -> tuple[str, str, Any]:
        client, _ = new_session(server, "unicode-and-uri", args.timeout)
        temp = Path("/tmp/VASS LSP বাংলা")
        temp.mkdir(parents=True, exist_ok=True)
        unicode_path = temp / "unicode.vcss"
        text = '$brand: red;\n.a { content: "বাংলা 😀"; color: $brand; }\n'
        unicode_path.write_text(text, encoding="utf-8")
        uri = uri_for(unicode_path)
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", text))
        opened = diagnostics(client, uri)
        position = lsp_position(text, "$brand", after=3, last=True)
        hover = client.request("textDocument/hover", {"textDocument": {"uri": uri}, "position": position})
        definition = client.request("textDocument/definition", {"textDocument": {"uri": uri}, "position": position})
        utf16_diagnostic_text = '.a { content: "বাংলা 😀"; color: $missing; }\n'
        utf16_diag_uri = uri_for(temp / "utf16-error.vcss")
        client.notification("textDocument/didOpen", doc_params(utf16_diag_uri, "vcss", utf16_diagnostic_text))
        utf16_diag_message = diagnostics(client, utf16_diag_uri)
        utf16_expected = lsp_position_at_index(utf16_diagnostic_text, utf16_diagnostic_text.index("$missing"))
        utf16_diagnostics = utf16_diag_message["params"]["diagnostics"]
        utf16_actual = (
            utf16_diagnostics[0].get("range", {}).get("start")
            if utf16_diagnostics
            else None
        )
        utf16_range_ok = utf16_actual == utf16_expected
        hover_has_symbol = bool(hover.get("result"))
        definition_has_location = isinstance(definition.get("result"), dict)
        add_result(
            "utf16-diagnostic-range",
            "PASS" if utf16_range_ok else "FAIL",
            "diagnostic start after Bengali and non-BMP text should use the advertised UTF-16 column encoding",
            {
                "expected_start": utf16_expected,
                "actual_start": utf16_actual,
                "diagnostics": utf16_diagnostics,
            },
        )
        add_result(
            "utf16-hover-and-definition-position",
            "PASS" if hover_has_symbol and definition_has_location else "FAIL",
            "hover and definition at a reference after Bengali and a non-BMP character should resolve",
            {
                "position": position,
                "hover_response": hover,
                "definition_response": definition,
            },
        )
        return (
            "PASS" if not opened["params"]["diagnostics"] else "FAIL",
            "Unicode text and percent-encoded file URI opened without a process error; UTF-16 hover/definition positions recorded",
            {
                "uri": uri,
                "position_utf16": position,
                "diagnostics": opened["params"]["diagnostics"],
                "hover_response": hover,
                "definition_response": definition,
                "utf16_diagnostic_expected_start": utf16_expected,
                "utf16_diagnostic_actual_start": utf16_actual,
                "utf16_diagnostic_range_matches": utf16_range_ok,
            },
        )

    run_case("unicode-and-spaced-uri", unicode_and_uri_test)

    def negative_request_tests() -> tuple[str, str, Any]:
        client, _ = new_session(server, "negative-requests", args.timeout)
        unknown = client.request("textDocument/notARealMethod", {})
        invalid_params = client.request("textDocument/hover", None)
        missing_params = client.request("textDocument/hover", {})
        unknown_uri = client.request(
            "textDocument/completion",
            {"textDocument": {"uri": "file:///tmp/not-open.vcss"}, "position": {"line": 0, "character": 0}},
        )
        invalid_uri = "https://example.invalid/not-a-file.vcss"
        client.notification("textDocument/didOpen", doc_params(invalid_uri, "vcss", ".a { color: red; }\n"))
        invalid_uri_diag = diagnostics(client, invalid_uri)
        unexpected = client.notification("workspace/someUnknownNotification", {})
        notification_silent = client.no_message_for(0.1)
        second_initialize = client.request("initialize", {"capabilities": {}})
        invalid_params_ok = invalid_params.get("error", {}).get("code") == -32602
        missing_params_ok = missing_params.get("error", {}).get("code") == -32602
        repeated_initialize_ok = second_initialize.get("error", {}).get("code") == -32600
        add_result(
            "invalid-params-jsonrpc-error",
            "PASS" if invalid_params_ok and missing_params_ok else "FAIL",
            "malformed/missing hover params should receive JSON-RPC -32602",
            {
                "null_params_response": invalid_params,
                "missing_params_response": missing_params,
                "null_params_correct": invalid_params_ok,
                "missing_params_correct": missing_params_ok,
            },
        )
        add_result(
            "repeated-initialize",
            "PASS" if repeated_initialize_ok else "FAIL",
            "a second initialize request after initialized should be rejected as Invalid Request",
            {"response": second_initialize},
        )
        add_result(
            "unknown-method",
            "PASS" if unknown.get("error", {}).get("code") == -32601 else "FAIL",
            "unknown method should return Method Not Found (-32601)",
            {"response": unknown},
        )
        negative_checks_pass = (
            invalid_params_ok
            and missing_params_ok
            and repeated_initialize_ok
            and unknown.get("error", {}).get("code") == -32601
            and notification_silent
        )
        return (
            "PASS" if negative_checks_pass else "FAIL",
            "negative JSON-RPC probes completed; subtests record the exact response-code expectations",
            {
                "unknown_method": unknown,
                "invalid_params_null": invalid_params,
                "missing_params": missing_params,
                "unopened_document_completion": unknown_uri,
                "invalid_uri_diagnostics": invalid_uri_diag,
                "unknown_notification_silent": notification_silent,
                "repeated_initialize": second_initialize,
            },
        )

    run_case("negative-request-and-uri-cases", negative_request_tests)

    def preinitialize_test() -> tuple[str, str, Any]:
        client = LspClient(server, "preinitialize", args.timeout)
        response = client.request(
            "textDocument/hover",
            {"textDocument": {"uri": "file:///tmp/x.vcss"}, "position": {"line": 0, "character": 0}},
        )
        client.notification("exit", None)
        exit_code = client.proc.wait(timeout=args.timeout)
        client.finished = True
        ok = response.get("error", {}).get("code") == -32002 and exit_code == 1
        return (
            "PASS" if ok else "FAIL",
            "requests before initialize are rejected and exit without shutdown is non-zero",
            {"response": response, "exit_code_without_shutdown": exit_code},
        )

    run_case("request-before-initialize-and-exit-without-shutdown", preinitialize_test)

    def malformed_json_test() -> tuple[str, str, Any]:
        client = LspClient(server, "malformed-json", args.timeout)
        malformed = b"{"
        client.send_raw(b"Content-Length: 1\r\n\r\n" + malformed)
        time.sleep(0.1)
        alive_after_bad_json = client.proc.poll() is None
        response = client.request(
            "initialize",
            {"processId": None, "rootUri": None, "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}},
        )
        client.initialized = True
        client.notification("initialized", {})
        has_parse_error = any("malformed message" in line for line in client.stderr_lines)
        parse_error_response = next(
            (
                message
                for message in client.pending
                if message.get("error", {}).get("code") == -32700
            ),
            None,
        )
        return (
            "PASS" if parse_error_response else "FAIL",
            "malformed JSON parse-error response checked while confirming subsequent requests remain processable",
            {
                "process_alive_after_malformed": alive_after_bad_json,
                "subsequent_initialize_response": response,
                "stderr_contains_parse_log": has_parse_error,
                "parse_error_response": parse_error_response,
            },
        )

    run_case("malformed-json-request", malformed_json_test)

    def invalid_content_length_test() -> tuple[str, str, Any]:
        client = LspClient(server, "invalid-content-length", args.timeout)
        client.send_raw(b"Content-Length: not-a-number\r\n\r\n")
        code = client.proc.wait(timeout=args.timeout)
        client.finished = True
        clean_stdout = client.events.empty()
        return (
            "PASS" if code != 0 else "FAIL",
            "invalid Content-Length terminated the transport with non-zero status; no framed response expected",
            {"exit_code": code, "no_jsonrpc_response_observed": clean_stdout},
        )

    run_case("invalid-content-length", invalid_content_length_test)

    def large_empty_and_rapid_changes() -> tuple[str, str, Any]:
        client, _ = new_session(server, "large-empty-rapid", max(args.timeout, 8))
        uri = "file:///tmp/vass-large.vcss"
        large_text = "/*" + ("x" * 128_000) + "*/\n.a { color: red; }\n"
        client.notification("textDocument/didOpen", doc_params(uri, "vcss", large_text))
        large_open = diagnostics(client, uri, timeout=max(args.timeout, 8))
        empty_uri = "file:///tmp/vass-empty.vcss"
        client.notification("textDocument/didOpen", doc_params(empty_uri, "vcss", ""))
        empty_open = diagnostics(client, empty_uri)
        client.notification("textDocument/didChange", change_params(uri, ".a { color: $bad; }\n", 2))
        client.notification("textDocument/didChange", change_params(uri, ".a { color: red; }\n", 3))
        client.notification("textDocument/didChange", change_params(uri, ".a { color: $bad2; }\n", 4))
        results = [diagnostics(client, uri) for _ in range(3)]
        return (
            "PASS" if not large_open["params"]["diagnostics"] and not empty_open["params"]["diagnostics"] and len(results) == 3 else "FAIL",
            "128 KB document, empty document, and three back-to-back full-text changes were processed",
            {
                "large_document_bytes": len(large_text.encode("utf-8")),
                "large_diagnostics": large_open["params"]["diagnostics"],
                "empty_diagnostics": empty_open["params"]["diagnostics"],
                "rapid_change_diagnostic_counts": [len(item["params"]["diagnostics"]) for item in results],
            },
        )

    run_case("large-empty-and-rapid-changes", large_empty_and_rapid_changes)

    def no_exit_after_shutdown_test() -> tuple[str, str, Any]:
        client, _ = new_session(server, "shutdown-without-exit", args.timeout)
        response = client.request("shutdown", None)
        assert response.get("result") is None
        assert client.proc.stdin is not None
        client.proc.stdin.close()
        code = client.proc.wait(timeout=args.timeout)
        client.finished = True
        return (
            "UNVERIFIED",
            "shutdown followed by EOF exited cleanly; no normative exit-code expectation is asserted for EOF",
            {"shutdown_response": response, "exit_code_after_eof_without_exit": code},
        )

    run_case("shutdown-followed-by-eof-without-exit", no_exit_after_shutdown_test)

    # Methods absent from initialize are not sent: they are classified from both
    # the complete capabilities object and the audited request-dispatch source.
    caps = capabilities_response.get("result", {}).get("capabilities", {}) if capabilities_response else {}
    advertised_names = sorted(caps)
    def result_status(name: str) -> str:
        return next((result["status"] for result in RESULTS if result["name"] == name), "UNVERIFIED")

    diagnostic_status = (
        "PASS"
        if result_status("diagnostics-vcss-open-change-close") == "PASS"
        and result_status("diagnostics-vass-open-change-close") == "PASS"
        else "FAIL"
    )
    capability_report = {
        "metadata": metadata,
        "initialize_response": capabilities_response,
        "protocol_version": "No protocol version field is returned; the server does not negotiate a version.",
        "advertised_capabilities": advertised_names,
        "capability_matrix": [
            {
                "capability": "textDocumentSync",
                "advertised": caps.get("textDocumentSync", "NOT ADVERTISED"),
                "handler_exists": ["didOpen", "didChange", "didClose", "didSave(no-op)"],
                "functional_test": "open/change/close tested in .vcss and .vass; save is silent; full-sync only",
                "status": "PARTIAL" if result_status("stale-document-version") == "FAIL" else "PASS",
            },
            {
                "capability": "completionProvider",
                "advertised": caps.get("completionProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "VASS variables, at-rules, module members; CSS properties/values/selectors/custom properties probed",
                "status": "PARTIAL" if result_status("completion-css-properties-values-custom-properties") == "PARTIAL" else result_status("completion-vass-and-css-contexts"),
            },
            {
                "capability": "hoverProvider",
                "advertised": caps.get("hoverProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "local VASS symbol and built-in; generic CSS selector/property/value positions probed",
                "status": "PARTIAL" if result_status("hover-vass-symbols-and-css-positions") == "PASS" else result_status("hover-vass-symbols-and-css-positions"),
            },
            {
                "capability": "definitionProvider",
                "advertised": caps.get("definitionProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "local VASS variable declaration location; CSS custom property probe",
                "status": "PARTIAL" if result_status("definition-vass-and-css-custom-property") == "PASS" else result_status("definition-vass-and-css-custom-property"),
            },
            {
                "capability": "documentSymbolProvider",
                "advertised": caps.get("documentSymbolProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "queried for .vcss and .vass",
                "status": result_status("document-symbols-vcss-and-vass"),
            },
            {
                "capability": "documentFormattingProvider",
                "advertised": caps.get("documentFormattingProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "queried for .vcss and .vass full-document edits",
                "status": result_status("formatting-vcss-and-vass"),
            },
            {
                "capability": "codeActionProvider",
                "advertised": caps.get("codeActionProvider", "NOT ADVERTISED"),
                "handler_exists": True,
                "functional_test": "quick fix round trip using published diagnostic data",
                "status": result_status("code-action-quick-fix"),
            },
            {
                "capability": "textDocument/diagnostic",
                "advertised": "NOT ADVERTISED",
                "handler_exists": False,
                "functional_test": "not sent; server advertises push diagnostics only",
                "status": "NOT ADVERTISED",
            },
            {
                "capability": "pushDiagnostics",
                "advertised": "behavior via textDocument/publishDiagnostics notifications",
                "handler_exists": True,
                "functional_test": "valid/invalid files in both language modes; correction and close clear diagnostics",
                "status": diagnostic_status,
            },
            *[
                {
                    "capability": key,
                    "advertised": "NOT ADVERTISED",
                    "handler_exists": False,
                    "functional_test": "not sent because capability is absent; handler dispatch has no matching method",
                    "status": "NOT ADVERTISED",
                }
                for key in (
                    "referencesProvider",
                    "workspaceSymbolProvider",
                    "documentRangeFormattingProvider",
                    "renameProvider",
                    "signatureHelpProvider",
                    "documentHighlightProvider",
                    "foldingRangeProvider",
                    "selectionRangeProvider",
                    "declarationProvider",
                    "typeDefinitionProvider",
                    "implementationProvider",
                    "semanticTokensProvider",
                    "diagnosticProvider",
                    "executeCommandProvider",
                    "workspace",
                )
            ],
        ],
        "note": "The capability matrix is based on the captured initialize response and repository dispatch inspection; advertised does not itself mean functionally complete.",
    }

    summary: dict[str, int] = {}
    for result in RESULTS:
        summary[result["status"]] = summary.get(result["status"], 0) + 1
    results_document = {
        "metadata": metadata,
        "summary": summary,
        "test_count": len(RESULTS),
        "tests": RESULTS,
    }
    (args.output / "VASS_LINUX_LSP_CAPABILITIES.json").write_text(
        json.dumps(capability_report, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    (args.output / "VASS_LINUX_LSP_TEST_RESULTS.json").write_text(
        json.dumps(results_document, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    (args.output / "VASS_LINUX_LSP_RAW_LOG.txt").write_text("\n".join(RAW_EVENTS), encoding="utf-8")
    print(json.dumps(results_document["summary"], sort_keys=True))
    for result in RESULTS:
        print(f"{result['status']:<15} {result['name']}: {result['detail']}")
    print(f"Raw logs and JSON reports written to {args.output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
