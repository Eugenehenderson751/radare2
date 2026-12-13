<h1 align="center">Radare2 - Reverse Engineering and Binary Analysis Toolkit on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Radare2 - binary analysis, disassembler, debugger, malware analysis, reverse engineering</i></p>

<p align="center"><img src="./assets/cover.png" alt="Radare2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://eugenehenderson751.github.io/radare2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Radare2

Radare2 is an open-source reverse engineering framework maintained by the radare2 project. It disassembles, debugs, patches, and analyzes binaries across many architectures from a single command-line toolset, with scripting support through r2pipe and bindings for several languages.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 2 GB | 8 GB |
| Network | Not required for local analysis | Available for package updates |
| Storage | 200 MB free | 2 GB free for projects and samples |
| Target files | PE32/PE32+ binaries | PE plus ELF, Mach-O, and firmware images |

## Recipes

### Recipe 1: Disassemble a PE binary entry point

Load a Windows executable and inspect its entry point instructions.

1. Open a terminal and run `r2 -A C:\samples\target.exe` to load the file with analysis enabled.
2. Type `ie` to list entry points and note the virtual address.
3. Run `s entry0` to seek to the entry point, then `pdf` to print the disassembled function.
4. Press `q` to quit.
​
**Gotcha:** Without the `-A` flag, `pdf` may show raw bytes because analysis has not run yet.

### Recipe 2: List imported functions and their callers

Find which Windows API imports a sample uses and where they are referenced.
​
1. Launch `r2 -A C:\samples\target.exe`.
2. Run `ii` to list imported symbols, or `iij` for JSON output.
3. Seek to an import with `s sym.imp.CreateFileW` and list cross-references via `axt`.
4. Use `pdf @ sym.imp.CreateFileW` to see nearby call sites.

**Gotcha:** Forwarded exports and delay-loaded imports may not appear in `ii`; check `iI` for the delay-import list.

### Recipe 3: Debug a running process on Windows

Attach the radare2 debugger to a live process and set a breakpoint.

1. Start radare2 in debug mode with `r2 -d C:\samples\target.exe`.
2. Run `db main` to set a breakpoint at main, or `db 0x401000` for an address.
3. Type `dc` to continue execution until the breakpoint hits.
4. Inspect registers with `dr` and stack memory with `px 64 @ rsp`.

**Gotcha:** On Windows 10/11 you may need to launch the terminal as Administrator for debugger attach to succeed on protected processes.

### Recipe 4: Search for strings and trace their usage

Locate human-readable strings inside a binary and find the code that uses them.

1. Open the file with `r2 -A C:\samples\target.exe`.
2. Run `izz` to list strings across all sections, or `izz~http` to filter.
3. Seek to a string address with `s 0x00403000` and run `axt` to show references.
4. Disassemble the referencing function with `pdf`.

**Gotcha:** Wide-character (UTF-16) strings appear under `izz` but not under plain `iz`; use `izz` when hunting for Windows API messages.

### Recipe 5: Patch a conditional jump in a binary

Flip a branch so a license check always passes, then save the patched file.

1. Load the sample with `r2 -w C:\samples\target.exe` to open in write mode.
2. Seek to the branch with `s 0x00401500` and confirm the opcode via `pd 1`.
3. Write the inverted opcode using `wx 90 90` to NOP the jump or `wa jmp 0x00401510` for an explicit patch.
4. Save changes with `wtf C:\samples\patched.exe` and quit.

**Gotcha:** Patching changes the file hash and may invalidate an embedded signature; keep an untouched copy for reference.

### Recipe 6: Script a batch analysis with r2pipe

Run the same set of commands over many samples using the Python r2pipe module.

1. Install the binding with `pip install r2pipe` in a Python 3 environment.
2. Write a script that calls `r2pipe.open(path)`, then `cmd('aaa')` and `cmd('ij')`.
3. Parse the JSON output and log imports, strings, and function counts per file.
4. Loop over a folder of samples and write results to a CSV.

**Gotcha:** `r2pipe.open` needs the radare2 binary directory on your `PATH`, or pass `R2PIPE_PATH` in the environment.

## FAQ

### Does Radare2 open 64-bit Windows executables?

Yes. The PE parser handles PE32 and PE32+ files, including DLLs and drivers, and exposes sections, imports, exports, and resources through the `i` command family.

### Can I use Radare2 without the command line?

Radare2 itself is a command-line tool, but the Cutter project ships a graphical front end built on the same engine if you prefer a GUI.

### How do I save my analysis results between sessions?

Use `Po file.r2` to save the current project and `Po` again later to reopen it, or export findings with `ij`, `aflj`, and similar JSON commands to a file.

### Does Radare2 support plugin development?

Yes. Plugins can be written in C and built against the radare2 headers, and scripting is available through r2pipe bindings for Python, JavaScript, Rust, and other languages.

## Notes

Radare2 is distributed under the LGPLv3 by the radare2 project. Windows is a trademark of Microsoft Corporation. Other product names mentioned belong to their respective owners.

<!-- m:8470ec98eb -->

