#!/usr/bin/env python3
"""Run checkout smoke tests through a temporary kind gateway port forward."""
import os
from pathlib import Path
import subprocess
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    context = os.getenv("K8S_CONTEXT", "kind-icart")
    namespace = os.getenv("K8S_NAMESPACE", "icart")
    port = os.getenv("K8S_LOCAL_PORT", "13001")
    gateway = f"http://127.0.0.1:{port}"
    env = os.environ.copy()
    env.update(ICART_RUNTIME="k8s", ICART_GATEWAY_URL=gateway, ICART_SEED_FILE=".seed.k8s.local.json")
    command = ["kubectl", "--context", context, "-n", namespace, "port-forward", "--address", "127.0.0.1", "service/api-gateway", f"{port}:3000"]
    tunnel = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(60):
            if tunnel.poll() is not None:
                raise RuntimeError("gateway port forward ended before readiness")
            try:
                with urllib.request.urlopen(gateway + "/readyz", timeout=2) as response:
                    if response.status == 200:
                        break
            except (urllib.error.URLError, TimeoutError):
                time.sleep(0.5)
        else:
            raise TimeoutError("gateway did not become ready")
        subprocess.run(["python3", "scripts/seed.py"], cwd=ROOT, env=env, check=True)
        subprocess.run(["python3", "scripts/test-e2e.py"], cwd=ROOT, env=env, check=True)
    finally:
        tunnel.terminate()
        try:
            tunnel.wait(timeout=5)
        except subprocess.TimeoutExpired:
            tunnel.kill()
            tunnel.wait()
    print(f"Kubernetes checkout smoke test passed in {namespace} ({context})")


if __name__ == "__main__":
    main()
