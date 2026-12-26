#!/usr/bin/env python3
"""Safe wrapper around the SonarQube Web API using SONARQUBE_TOKEN from .env."""

from __future__ import annotations

import argparse
import base64
import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

DEFAULT_BASE_URL = "https://sonarqube.tryde.dyndns.org"
DEFAULT_ENV_FILE = Path(".env")


def load_dotenv_token(env_path: Path = DEFAULT_ENV_FILE, var_name: str = "SONARQUBE_TOKEN") -> str:
    """Load SONARQUBE_TOKEN from .env (or existing env) without exposing its value."""
    existing = os.environ.get(var_name, "").strip()
    if existing:
        return existing

    if not env_path.is_file():
        raise RuntimeError(f"Missing {env_path} and {var_name} is not set in environment.")

    for raw_line in env_path.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("export "):
            line = line[len("export ") :].strip()
        if "=" not in line:
            continue
        key, val = line.split("=", 1)
        if key.strip() != var_name:
            continue
        val = val.strip()
        if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
            val = val[1:-1]
        if val:
            return val

    raise RuntimeError(f"{var_name} not found or empty in {env_path}.")


class SonarQubeClient:
    """Thin client for SonarQube REST/Web API endpoints."""

    def __init__(
        self,
        token: str,
        base_url: str = DEFAULT_BASE_URL,
        timeout: float = 30.0,
    ) -> None:
        if not token:
            raise ValueError("SonarQube token must not be empty.")
        self._token = token
        self.base_url = base_url.rstrip("/")
        self.timeout = timeout
        auth_bytes = f"{self._token}:".encode("utf-8")
        self._basic_header = "Basic " + base64.b64encode(auth_bytes).decode("ascii")

    def __repr__(self) -> str:
        return f"SonarQubeClient(base_url={self.base_url!r}, token='***REDACTED***')"

    def get(self, endpoint: str, params: dict[str, Any] | None = None) -> Any:
        """Perform an authenticated GET request against /api/..."""
        path = endpoint if endpoint.startswith("/") else f"/{endpoint}"
        url = f"{self.base_url}{path}"
        if params:
            filtered = {k: v for k, v in params.items() if v is not None}
            if filtered:
                url = f"{url}?{urllib.parse.urlencode(filtered)}"

        req = urllib.request.Request(
            url=url,
            method="GET",
            headers={
                "Authorization": self._basic_header,
                "Accept": "application/json",
            },
        )

        try:
            with urllib.request.urlopen(req, timeout=self.timeout) as resp:
                body = resp.read().decode("utf-8")
                if not body:
                    return {}
                return json.loads(body)
        except urllib.error.HTTPError as exc:
            # Avoid logging request headers or token; report HTTP status and safe endpoint path only.
            raise RuntimeError(f"SonarQube HTTP {exc.code} on {path}") from None
        except urllib.error.URLError as exc:
            raise RuntimeError(f"SonarQube connection error on {path}: {exc.reason}") from None
        except json.JSONDecodeError:
            raise RuntimeError(f"Invalid JSON response from SonarQube on {path}") from None

    def ping(self) -> bool:
        """Check server liveness via /api/system/ping."""
        req = urllib.request.Request(
            url=f"{self.base_url}/api/system/ping",
            method="GET",
            headers={"Authorization": self._basic_header},
        )
        try:
            with urllib.request.urlopen(req, timeout=self.timeout) as resp:
                return resp.status == 200
        except Exception:
            return False

    def search_projects(self, query: str | None = None, page_size: int = 50) -> Any:
        params: dict[str, Any] = {"ps": page_size}
        if query:
            params["q"] = query
        return self.get("/api/projects/search", params=params)

    def get_issues(
        self,
        component_keys: str | None = None,
        statuses: str | None = None,
        severities: str | None = None,
        page_size: int = 100,
    ) -> Any:
        return self.get(
            "/api/issues/search",
            params={
                "componentKeys": component_keys,
                "statuses": statuses,
                "severities": severities,
                "ps": page_size,
            },
        )

    def get_quality_gate_status(self, project_key: str) -> Any:
        return self.get("/api/qualitygates/project_status", params={"projectKey": project_key})


def main() -> None:
    parser = argparse.ArgumentParser(description="Query SonarQube API using .env token")
    parser.add_argument("--env-file", type=Path, default=DEFAULT_ENV_FILE, help="Path to .env file")
    parser.add_argument("--base-url", default=DEFAULT_BASE_URL, help="SonarQube base URL")
    parser.add_argument(
        "endpoint",
        help="API endpoint path, e.g. /api/projects/search or /api/issues/search",
    )
    parser.add_argument(
        "--param",
        action="append",
        default=[],
        metavar="KEY=VALUE",
        help="Query parameter (can be passed multiple times)",
    )
    args = parser.parse_args()

    params: dict[str, str] = {}
    for item in args.param:
        if "=" not in item:
            print(f"Invalid --param format (expected KEY=VALUE): {item}", file=sys.stderr)
            sys.exit(2)
        k, v = item.split("=", 1)
        params[k.strip()] = v

    try:
        token = load_dotenv_token(args.env_file)
        client = SonarQubeClient(token=token, base_url=args.base_url)
        data = client.get(args.endpoint, params=params or None)
    except RuntimeError as exc:
        print(f"Error: {exc}", file=sys.stderr)
        sys.exit(1)

    print(json.dumps(data, indent=2))


if __name__ == "__main__":
    main()