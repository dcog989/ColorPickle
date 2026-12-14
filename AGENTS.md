# Agent Directives

## Project Specifics

- Name: ColorPickle
- Description: Linux screen color picker. Pick a pixel or drag-select a region from anywhere on screen, get the color in any common format, copy it. One glance, one click.
- Tech: Rust (single binary); `egui`/`eframe` GUI (`winit` via eframe); capture via `x11rb`, `ashpd`, `zbus`, `wayland-client`/`wayland-protocols`; clipboard via `arboard` (with the `wl-clipboard-rs` Wayland backend); `palette`; `lucide-icons`; `clap`, `serde`, `toml`, `directories`, `anyhow`, `thiserror`, `tracing`, `image`; Lefthook + Cocogitto.

See `README.md` for usage, configuration, install and distribution.

### Environment

- fish is the shell: user-facing commands must be fish-compatible.
- `bun` for JS/TS; `yay` (not paru) for AUR packages.
- `sudo` needs a password: give the exact command for the user to run.

### Key Files

- `src/main.rs` — entry point; clipboard-helper dispatch, then `clap` launch-mode dispatch
- `src/cli.rs` — `clap` args and `LaunchMode`
- `src/config.rs` — `Config` load/path via `directories` + `toml`
- `src/state.rs` — `State` (pick history) load/path under `$XDG_STATE_HOME`
- `src/persistence.rs` — atomic toml load/save shared by `Config` and `State`
- `src/logging.rs` — `tracing` subscriber: daily-rotating file log under `$XDG_STATE_HOME/colorpickle/logs` plus stderr; level from `RUST_LOG`, `--log-level` or `config.toml`
- `src/color/mod.rs` — `ColorFormat` (HEX, RGB, HSL, HSV, Oklch, Oklab, P3, CMYK) and `Precision`
- `src/color/parse.rs` — input parsing: HEX, `rgb`/`hsl`/`hsv`/`oklch`/`oklab`/`cmyk`, `color(display-p3 …)`, CSS color names
- `src/color/okhsl.rs` — Okhsl internal color model, backed by `palette::Okhsl`
- `src/color/harmony.rs` — harmony swatch math; `src/color/apca.rs` — APCA contrast
- `src/capture/` — capture backends (KWin D-Bus, `ext-image-copy-capture`, X11, XDG portal) dispatched through a function-pointer `Backend` table in `capture/mod.rs`
- `src/ui/` — main window (color background), picker overlay, capture/session controller, theme; `main_window/` holds the history, about, settings, slider and toast panels
- `src/clipboard.rs` — clipboard writes via `arboard`, handed to a re-exec'd helper process

### Workflow

- Install: `just install` (needs `pkg-config`, Wayland and `libxkbcommon` development headers)
- Dev: `just run`
- Check lint, format, conventions, tests and workflow lint: `just check`
- Test: `just test`
- Lint: `just lint`
- Format: `just format`
- Build: `just build`
- Package: `just package` (needs `cargo-deb`, `cargo-generate-rpm`, `linuxdeploy`)
- Missing tools: `just doctor`

### Tools

- File tools (glob, grep, read, write, edit, shell) are called directly, never as `tools.*` inside `execute`, which exposes only `browser.*`, `opencode.*` and `search()` results.

### Patterns

- Internal color state is always Okhsl; convert via sRGB as the interchange for all copy formats and the picker pipeline.
- Backends are a function-pointer `Backend` table in `capture/mod.rs`, not a trait; each returns a plain frame, so the picker overlay stays agnostic to X11 vs Wayland.
- Single-binary, two launch modes via `clap`: UI mode (default) and picker mode.
- No menus, no settings pane, no tabs — preserve the one-glance model.
- User data is split so picking never rewrites settings: `$XDG_CONFIG_HOME/colorpickle/config.toml` (`launch_mode`, `default_format`, `precision`, `log_level`), history in `$XDG_STATE_HOME/colorpickle/state.toml`, logs in `$XDG_STATE_HOME/colorpickle/logs`.

### Architecture Notes

- Capture happens once, before the overlay is mapped — never per-move, so the always-on-top overlay cannot capture itself or re-trigger permission prompts.
- The clipboard is owned by a re-exec'd copy of the binary: `clipboard::set_text` spawns `current_exe()` with `COLORPICKLE_CLIPBOARD_SERVE=1` and pipes the text to its stdin, so the selection outlives the window. `main` checks that variable before `clap` and logging, so the helper opens no window and writes no log; if the spawn fails, an in-process `arboard::Clipboard` is used.
- Backend preference order: KWin `org.kde.KWin.ScreenShot2` → `ext-image-copy-capture` → X11 `GetImage` → XDG desktop portal.
- Compositor-native pickers are deliberately not used (KWin `ColorPicker.pick()`, `hyprpicker`): they return a single pixel and expose no frame, so they cannot drive the magnifier or drag-average.
- KWin allowlists `ScreenShot2` callers via `X-KDE-DBUS-Restricted-Interfaces` in a `.desktop`: it canonicalises the entry's first `Exec` token and compares it to `/proc/<pid>/exe`, so `Exec` must be an absolute path (a bare `colorpickle` never matches). An AppImage runs from a temp mount and is denied, falling back to the portal.
- `ext-image-copy-capture` is a staging protocol; its backend opens its own Wayland connection rather than sharing `winit`'s, and captures only the output containing the cursor (falling back to the output at the origin).
- Capture is single-output: KWin captures the cursor's monitor by name with `CaptureScreen` (falling back to `CaptureActiveScreen`), X11 captures the cursor's monitor, and the `ext-image-copy-capture` backend picks the cursor's output; there is no multi-output stitching.
- CMYK output is computed manually; `palette`'s Okhsl reports hue in degrees (0–360), not 0–1 turns.
- Distribution: AppImage is primary, with `.deb`, `.rpm`, AUR and source installs alongside.

### File System Access

- Allowed: project root and below, plus `/tmp/*`.
- Read-only: `.env*`, `.git/`, `.docs/`, `/etc`, `~/.config`, `~/.local`, `~/Pictures/Screenshots/`.
- Everything else needs permission.
- Confirm before: adding or removing dependencies, anything outside the project root, deleting files, any destructive change.

### Verification

- Do not run test, lint, format or type-check commands unless the user asks; when they do, use the stage recipe (`just test`, `just lint`, `just format-check`), never the tool underneath.

---

## General Guidelines

### Code Changes

Apply these to code; answer other questions normally.

- Smallest complete change: reuse an existing helper the way the code does; else the stdlib or platform; else an installed dependency; else one line; else the minimum new code. No dependency for a few lines.
- Know the blast radius before editing: what it breaks for users (data it would destroy or expose, callers that stop working), and every caller, test, fixture, config and export it touches. Then finish it.
- Keep the codebase's structure: its layers, interfaces and conventions; improve incrementally, no rewrites; split files over 400 lines that mix concerns.
- When sizes tie, pick the option correct on edge cases; a one-liner that needs decoding is not short.
- For non-trivial work, propose the approach and confirm first, architectural changes included.
- No speculative options, flags, wrappers or "for later" code. Deletion beats addition: if the feature need not exist, say so in one line.
- Bug fix: root cause once in the shared code; moved or merged code keeps its validation and error handling.
- Never cut: input validation at trust boundaries, error handling that prevents data loss, security, accessibility, calibration the hardware needs, anything the user asked for.
- Named constants, no magic numbers; explicit types where the language has them; explicit error types, no suppressed exceptions.
- Comment only the non-obvious why; a known limit gets `shortcut: <the limit>, <when to upgrade>`.
- Docs: update existing ones when a public interface changes; create none unless asked.
- No git mutations (commit, push, reset, rebase, amend) unless instructed.
- KDE HIG; APCA over WCAG; international spelling.

### Testing

- Test only logic worth guarding. No tests for trivial changes or what the environment cannot verify (UI layout, click mapping).
- Risky logic (branching, loops, parsers, money, security, permissions) gets one small test or an assert-based self-check.

### Commits

- Print a conventional commit message in a fenced block on completion. Body only when the why is not obvious. The body is one line with no newlines.

### Style

- One idea per sentence and line. Answer first; at most two lines of support.
- Instructions: numbered, one action each, no recap.
- Essential facts only. A question ends with a one-sentence `TL;DR:`.
- No preamble, restating, hedging, disclaimers, self-reference, closing offers, alternatives, or footers.
- State a risk only with a concrete failure mode and trigger.
- Ask when requirements are ambiguous.
