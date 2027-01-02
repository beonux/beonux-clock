# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation below /usr: the files that belong there, and that the program runs. `--gone` checks that none is left."""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

stage = Path(sys.argv[1])
WANTED = {
    "usr/bin/beonux-clock",
    "usr/bin/beonux-clock-window",
    "usr/lib/systemd/user/beonux-clock.service",
    "usr/share/applications/org.beonux.Clock.desktop",
    "usr/share/bash-completion/completions/beonux-clock",
    "usr/share/bash-completion/completions/beonux-clock-window",
    "usr/share/doc/beonux-clock/USER-MANUAL.md",
    "usr/share/doc/beonux-clock/USER-MANUAL.fr.md",
    "usr/share/fish/vendor_completions.d/beonux-clock-window.fish",
    "usr/share/fish/vendor_completions.d/beonux-clock.fish",
    "usr/share/licenses/beonux-clock/Apache-2.0.txt",
    "usr/share/licenses/beonux-clock/GPL-3.0-or-later.txt",
    "usr/share/licenses/beonux-clock/MIT.txt",
    "usr/share/man/man1/beonux-clock-window.1",
    "usr/share/man/fr/man1/beonux-clock-window.1",
    "usr/share/man/man1/beonux-clock.1",
    "usr/share/man/fr/man1/beonux-clock.1",
    "usr/share/zsh/site-functions/_beonux-clock",
    "usr/share/zsh/site-functions/_beonux-clock-window",
}
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
if not wanted:
    print("installation: nothing is left of it")
    raise SystemExit
program = stage / "usr/bin/beonux-clock"
# The menu and systemd start programs that must be there.
started = {
    "usr/lib/systemd/user/beonux-clock.service": "ExecStart=/usr/bin/beonux-clock plan",
    "usr/share/applications/org.beonux.Clock.desktop": "Exec=beonux-clock-window",
}
for path, line in started.items():
    if line not in (stage / path).read_text(encoding="utf-8").splitlines():
        raise SystemExit(f"{path} does not say {line}")
# A home of its own: the alarms of whoever builds this are not our business.
with tempfile.TemporaryDirectory() as home:
    own = {name: home for name in ("HOME", "XDG_STATE_HOME", "XDG_RUNTIME_DIR")}
    call = [program, "status", "--json"]
    said = json.loads(subprocess.run(call, capture_output=True, text=True, check=True, env=os.environ | own).stdout)
if (said["version"], said["timers"], said["next_alarm"]) != (1, [], None):
    raise SystemExit(f"the installed program says {said}")
print(f"installation: {len(found)} files, and the program says the time")
