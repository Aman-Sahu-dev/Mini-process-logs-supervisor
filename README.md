
# Mini Supervisor

A lightweight process supervisor written in Rust, designed to execute, monitor, and inspect child processes.

Mini Supervisor acts as a wrapper around program execution. It observes the lifecycle of spawned processes, captures their output, records termination details, and provides restart policies for handling failures.

The primary goal is to make process execution and debugging easier through structured execution records and hierarchical log inspection.

## Goals

- Execute programs through a unified command-line interface.
- Monitor child process lifecycles.
- Capture and process `stdout` and `stderr`.
- Track process IDs, execution duration, and exit codes.
- Organize execution output into a hierarchical structure for easier debugging.
- Support configurable restart policies.
- Prevent zombie processes by properly collecting child process termination statuses.

## Architecture

```text
src/
├── command/
│   ├── cli.rs
│   └── mod.rs
├── configuration/
├── supervisor/
├── synchronization/
├── log_processor/
└── main.rs
```

### Components

| Component | Responsibility |
|---|---|
| `command` | CLI argument parsing and command handling. |
| `configuration` | Execution settings, resource constraints, and restart policies. |
| `supervisor` | High-level application orchestration and process lifecycle management. |
| `synchronization` | Parent-child coordination, waiting, and output synchronization. |
| `log_processor` | Capturing, processing, and organizing process output. |

## Planned Execution Workflow

```text
User Command
     |
     v
CLI Argument Parsing
     |
     v
Configuration
     |
     v
Supervisor
     |
     v
Spawn Child Process
     |
     +---- Capture stdout
     |
     +---- Capture stderr
     |
     +---- Monitor lifecycle
     |
     v
Collect Exit Status
     |
     v
Process Execution Record
     |
     v
Apply Restart Policy
```

## Planned Features

- [ ] Command-line execution wrapper
- [ ] Child process spawning
- [ ] PID and lifecycle tracking
- [ ] Standard output and error capture
- [ ] Exit code collection
- [ ] Execution history
- [ ] Hierarchical log inspection
- [ ] Restart policies
- [ ] Restart attempt limits
- [ ] Graceful process termination
- [ ] Persistent execution records

## Technology

- **Language:** Rust
- **Process management:** Rust Standard Library (`std::process`)
- **Target platform:** Linux initially

## Development

Clone the repository:

```bash
git clone https://github.com/Aman-Sahu-dev/Mini-process-logs-supervisor
```

Build:

```bash
cargo build
```

Run:

```bash
cargo run
```

## Project Philosophy

Mini Supervisor is intended to remain small, understandable, and focused.

The project prioritizes:

- Explicit process lifecycle management.
- Clear separation of responsibilities.
- Minimal dependencies.
- Predictable execution behaviour.
- Readable and maintainable Rust code.

The objective is to understand operating-system process management through practical implementation rather than building an unnecessarily complex framework.

## Status

**Early development.**

Architecture and initial implementation are in progress.
