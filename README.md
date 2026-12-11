# Priority Setter

![Priority Setter](assets/screenshots/preview.png)


A compact, GPU-accelerated Windows CPU Priority Manager built in Rust with **Zed's GPUI** (`gpui 0.2.2`) and native Win32 APIs.

Priority Setter manages Windows Image File Execution Options (`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<exe>\PerfOptions\CpuPriorityClass`) with safe registry hygiene, live process discovery, native file browsing, and automatic UAC elevation.

## Repository Structure

```text
priority-setter/
├── Cargo.toml                  # Cargo workspace, shared dependencies & lint policy
├── README.md
├── .gitignore
├── assets/
│   ├── icons/
│   │   └── app.webp            # Source icon (auto-converted to 7-layer Win32 .ico at build)
│   └── screenshots/
│       └── preview.png         # Application preview screenshot
├── docs/                       # Production architecture, Win32 internals, GPUI patterns & ADRs
│   ├── README.md
│   ├── architecture.md
│   ├── windows-internals.md
│   ├── gpui-patterns.md
│   ├── roadmap.md
│   └── adr/
└── crates/
    ├── priority-core/          # Platform-agnostic domain model, validation, presets & ports
    ├── priority-win32/         # Win32 IFEO Registry, Toolhelp32 processes, UAC & file picker
    ├── priority-ui/            # Reusable GPUI design system, Global Theme, TextInput & widgets
    └── priority-app/           # Binary crate (`priority-setter.exe`): GPUI app, actions & build.rs
```

## Key Features

- **5 Priority Levels (High → Low)**: Supports **High** (`DWORD 3`), **Above Normal** (`DWORD 6`), **Normal** (`DWORD 2`), **Below Normal** (`DWORD 5`), and **Low** (`DWORD 1`) across Quick Apply, Active Rules, and Running Processes.
- **Safe IFEO Registry Hygiene**: Writes `PerfOptions\CpuPriorityClass` (`REG_DWORD`) and only removes `PerfOptions` or `<exe>` subkeys when completely empty—preserving unrelated Windows mitigations or debugger keys.
- **Automatic UAC Elevation**: Prompts for Administrator privileges via `ShellExecuteW("runas")` on launch when needed, with a graceful read-only fallback if UAC is declined.
- **Native `.exe` File Picker & Live Process Discovery**: Choose executables via Windows' native file dialog (`Browse...` / `Ctrl+O`), paste paths/names, or apply priorities directly to live running processes (`CreateToolhelp32Snapshot`).
- **Paired-Executable Guidance (`Read Me`)**: Built-in **Read Me** tab next to **Sync** (`Ctrl+3`) explaining launcher + game pairing (e.g., `cod.exe` + `Call of Duty Launcher.exe`).
- **Catppuccin Themes**: Built-in color palette wheel picker in the titlebar supporting all 4 official Catppuccin flavors (**Latte**, **Frappé**, **Macchiato**, and **Mocha**).
- **Native Windows Branding**: `build.rs` compiles `assets/icons/app.webp` into a multi-resolution (`16`–`256px`) PNG-encoded `.ico` embedded as Win32 resource ID `1` alongside `VERSIONINFO` metadata for Explorer, Taskbar, Alt-Tab, Task Manager, and UAC prompts.

## Documentation

See [docs/README.md](docs/README.md) for full engineering documentation:
- [System Architecture](docs/architecture.md)
- [Windows Internals & Win32 Implementation](docs/windows-internals.md)
- [GPUI Production Patterns & Pitfalls](docs/gpui-patterns.md)
- [Roadmap & Enterprise Hardening](docs/roadmap.md)
- [Architecture Decision Records (ADRs)](docs/adr/0001-gpui-and-hexagonal-workspace.md)

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` | Browse for an `.exe` file |
| `Ctrl+K` | Focus executable input |
| `Ctrl+R` / `F5` | Sync registry rules & running processes |
| `Ctrl+T` | Cycle Catppuccin themes (Mocha, Macchiato, Frappé, Latte) |
| `Ctrl+1` / `2` / `3` | Switch between Active Rules, Processes, and Read Me |
| `Ctrl+Q` | Quit |

## Build & Run

```powershell
# Run workspace unit tests
cargo test --workspace

# Run in development mode (with console logging)
cargo run -p priority-app

# Build optimized release binary (no console window)
cargo build --release -p priority-app
```

The release executable is output to `target\release\priority-setter.exe`.
