import os
import sys
import subprocess
import time
from datetime import datetime

def log(msg):
    print(f"[PROTOCOL] {msg}")
    sys.stdout.flush()

def run_cmd(cmd, cwd="."):
    log(f"Running: {' '.join(cmd)}")
    result = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if result.returncode != 0:
        log(f"FAILED: {result.stderr}")
    return result

def step_sync():
    log("--- SECTION 2: REPO & GIT SANITIZATION ---")
    run_cmd(["sh", "./scripts/sync_repo.sh"])

def step_analysis():
    log("--- SECTION 3: RE-ANALYSIS & ROADMAP EXTRACTION ---")
    # Simulate scanning for gaps
    gaps = []
    if not os.path.exists("spatial/models"):
        gaps.append("Missing spatial AI models directory.")

    # Spam-freeze: only append when a real gap was found, so every boot
    # does not grow TODO.md with empty headers.
    if gaps:
        with open("TODO.md", "a") as f:
            f.write(f"\n# Protocol Analysis {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}\n")
            for gap in gaps:
                f.write(f"- [ ] {gap}\n")
        log(f"Analysis complete. Recorded {len(gaps)} gap(s) in TODO.md.")
    else:
        log("Analysis complete. No gaps found; TODO.md left untouched.")

def step_documentation():
    log("--- SECTION 4: CORE DOCUMENTATION & VERSIONING ---")
    # Spam-freeze: every boot must not bump VERSION/CHANGELOG. Only bump on
    # explicit opt-in so validate_integrity (VERSION string in CHANGELOG) stays green.
    if os.environ.get("XRNET_ALLOW_VERSION_BUMP") != "1":
        log("Version bump skipped (set XRNET_ALLOW_VERSION_BUMP=1 to allow).")
        return
    # Centralized version bump logic
    try:
        with open("VERSION.md", "r") as f:
            v = f.read().strip().split('.')
            v[-1] = str(int(v[-1]) + 1)
            new_version = ".".join(v)
        with open("VERSION.md", "w") as f:
            f.write(new_version)

        with open("CHANGELOG.md", "a") as f:
            f.write(f"\n## [{new_version}] - {datetime.now().strftime('%Y-%m-%d')}\n")
            f.write("- Autonomous version bump via Executive Protocol.\n")
        log(f"Version bumped to {new_version}.")
    except Exception as e:
        log(f"Versioning failed: {e}")

def step_build():
    log("--- STEP 3: WORKSPACE CLEANUP & BUILD ---")
    run_cmd(["./build.sh"])

def main():
    log("=== EXECUTIVE PROTOCOL: AUTONOMOUS ENGINE STARTING ===")
    step_sync()
    step_analysis()
    step_documentation()
    step_build()
    log("=== EXECUTIVE PROTOCOL: COMPLETED ===")

if __name__ == "__main__":
    main()
