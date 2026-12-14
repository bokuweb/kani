# Copyright Kani Contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT

import re
import subprocess
import sys
import time
from pathlib import Path

here = Path(__file__).resolve().parent
output = Path(sys.argv[1]).resolve()
output.mkdir(parents=True)
source = (here / "reserve.rs").read_text()
kani = here.parent / "kani"
cases = [(2, 2), (4, 2), (2, 4), (8, 2), (2, 8), (16, 2), (2, 16)]

with (output / "runs.tsv").open("w") as table:
    print("trial\tcapacity\trequests\tstatus\tverification_s\twall_s", file=table)
    for trial in range(1, 6):
        for capacity, requests in cases if trial % 2 else reversed(cases):
            name = f"n{capacity}_r{requests}"
            path = output / f"{name}.rs"
            code = source
            for key, value in [("CAPACITY", capacity), ("REQUESTS", requests)]:
                default = f"const {key}: usize = 2;"
                if code.count(default) != 1:
                    raise ValueError(default)
                code = code.replace(default, f"const {key}: usize = {value};")
            path.write_text(code)
            start = time.monotonic()
            run = subprocess.run(
                [kani, "-Z", "unstable-options", "--harness-timeout", "10s",
                 "--output-format", "terse", path],
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            )
            elapsed = time.monotonic() - start
            log = output / f"{name}_{trial}.log"
            log.write_text(run.stdout)
            timing = re.search(r"Verification Time: ([0-9.]+)s", run.stdout)
            if run.returncode and "CBMC timed out" in run.stdout:
                status, seconds = "timeout", ""
            elif (not run.returncode and timing
                  and "2 of 2 cover properties satisfied" in run.stdout
                  and "1 successfully verified harnesses, 0 failures" in run.stdout):
                status, seconds = "pass", timing[1]
            else:
                sys.exit(f"Unexpected result in {log}")
            row = [trial, capacity, requests, status, seconds, round(elapsed, 3)]
            print(*row, sep="\t", file=table, flush=True)
            print(*row, flush=True)
