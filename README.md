# SigmaOS-bottles

SigmaOS Wine bottle manager CLI.

Bottles.

SigmaOS Bottles component (deployment).

## Build & Test

```sh
cargo build
cargo test
```


## Commands

```sh
sigmaos-bottles create <name> <gaming|application|custom> <prefix-path>
sigmaos-bottles list
sigmaos-bottles get <name>
sigmaos-bottles env <name>        # print effective WINE* environment
sigmaos-bottles remove <name>
sigmaos-bottles export            # JSON dump
sigmaos-bottles path              # state file location
```

State persists at `$XDG_STATE_HOME/sigmaos/bottles.json`.

## See Also

Related SigmaOS **general** repositories:

- [SigmaOS-ISO](../SigmaOS-ISO/README.md) — Build the SigmaOS live ISO from a manifest
- [SigmaOS-browser](../SigmaOS-browser/README.md) — Browser component for SigmaOS
- [SigmaOS-build-system](../SigmaOS-build-system/README.md) — GitHub description is a placeholder; component scope remains unclassified.
- [SigmaOS-config-system](../SigmaOS-config-system/README.md) — SigmaOS declarative configuration system
- [SigmaOS-genoffice](../SigmaOS-genoffice/README.md) — No GitHub description is set; component scope remains unclassified.
