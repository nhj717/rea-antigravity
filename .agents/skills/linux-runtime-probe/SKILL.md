---
name: linux-runtime-probe
description: Use when a Linux target binary is safe to execute locally and dynamic behavior (files, env vars, sockets, CLI flags, shared libs) narrows static RE scope before decompiling. Do NOT use on untrusted malware or kernel modules.
---
# Linux Runtime Probe
## Commands
- CLI usage/version: `timeout 5 <target> --help 2>&1 | head -n 40`
- Shared library resolution: `ldd <target> 2>&1 | head -n 30`
- File & network syscalls: `timeout 5 strace -f -s 80 -e trace=file,network <target> [args] 2>&1 | head -n 60`
- Library calls (if dynamically linked): `timeout 5 ltrace -s 80 <target> [args] 2>&1 | head -n 60`
## Protocol
1. Run `ldd` and `--help` first to identify config paths, flags, and runtime dependencies.
2. Capture bounded `strace` (`-e trace=file,network`) to locate exact config files, sockets, or error paths.
3. Feed observed file paths, ports, or error strings into `rea-mcp-workflow` as anchor strings/xrefs.
## Guardrails
- NEVER execute untrusted/suspected-malicious binaries outside a sandbox; return `BLOCKED` if safety is unclear.
- ALWAYS wrap dynamic probes in `timeout <N>` (`<= 10s`) and pipe output through `| head -n <N>`.
- NEVER dump full `strace` logs or core dumps into workspace notes.
## Verification
- Assert probe completes within timeout and yields concrete file/network/flag anchors or clean non-zero exit summary.
