# SigmaOS-settings-manager

System-wide settings management for SigmaOS.

## Features

- **Settings**: Key-value pairs with group organization
- **Schema Validation**: Type checking, min/max ranges, allowed values
- **Value Types**: String, int, float, bool, array
- **Read-Only**: Lock settings to prevent modification
- **Defaults**: Reset to schema-defined defaults
- **Groups**: Organize settings by category (network, desktop, system, etc.)
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/settings-manager.json`

## CLI

```
sigmaos-settings-manager register <key> <group> <type> <value>
sigmaos-settings-manager remove <key>
sigmaos-settings-manager list
sigmaos-settings-manager get <key>
sigmaos-settings-manager set <key> <value>
sigmaos-settings-manager reset <key>
sigmaos-settings-manager group <group>
sigmaos-settings-manager groups
sigmaos-settings-manager readonly <key> [true|false]
sigmaos-settings-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system
- [SigmaOS-desktop](https://github.com/AaryanSinghChauhan09/SigmaOS-desktop) — Desktop environment component for SigmaOS — currently a minimal scaffold; see STATUS.md for maturity
- [SigmaOS-system-logger](https://github.com/AaryanSinghChauhan09/SigmaOS-system-logger) — System logger for SigmaOS
