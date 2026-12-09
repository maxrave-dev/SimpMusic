#!/usr/bin/env python3
"""Build the opt-in iOS framework using the installed JDK 21, restoring daemon criteria."""
import os
import fcntl
import signal
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
criteria = root / "gradle/gradle-daemon-jvm.properties"
# Xcode and CLI builds share the daemon criteria; serialize this temporary override.
lock_path = root / ".gradle/ios-build.lock"
lock_path.parent.mkdir(parents=True, exist_ok=True)
lock = lock_path.open("w")
fcntl.flock(lock, fcntl.LOCK_EX)
override = b"toolchainVersion=21\n"
original = criteria.read_bytes()
if original == override:
    # A run killed with SIGKILL never reached its finally and left the override behind:
    # take the pinned criteria from git instead of restoring the override again.
    pinned = subprocess.run(["git", "show", "HEAD:gradle/gradle-daemon-jvm.properties"],
                            cwd=root, capture_output=True)
    if pinned.returncode == 0:
        original = pinned.stdout
# SIGTERM/SIGHUP (Xcode's Stop, a closed terminal) end Python without running finally;
# turn them into SystemExit so the pin is restored.
for sig in (signal.SIGTERM, signal.SIGHUP):
    signal.signal(sig, lambda signum, _: sys.exit(128 + signum))
env = os.environ.copy()
if not env.get("JAVA_HOME"):
    bundled = Path("/Applications/Android Studio.app/Contents/jbr/Contents/Home")
    if bundled.exists():
        env["JAVA_HOME"] = str(bundled)
tasks = sys.argv[1:] or [":iosFramework:linkDebugFrameworkIosSimulatorArm64"]
try:
    # The repository pins a vendor that may not be installed; use any local JDK 21.
    criteria.write_bytes(override)
    result = subprocess.run(
        [str(root / "gradlew"), "-PenableIos=true", *tasks,
         "--no-configuration-cache", "--console=plain"], cwd=root, env=env,
    )
finally:
    criteria.write_bytes(original)
sys.exit(result.returncode)
