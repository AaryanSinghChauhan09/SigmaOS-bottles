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

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Build the SigmaOS live ISO from a manifest
- [SigmaOS-firefox](https://github.com/AaryanSinghChauhan09/SigmaOS-firefox) — Browser component for SigmaOS
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — reproducible package build orchestration (sigma-build: sigpkg/deb/rpm/tarball) — SigmaOS package build system — build orchestration and packaging pipeline
- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system
- [SigmaOS-genoffice](https://github.com/AaryanSinghChauhan09/SigmaOS-genoffice) — office-document suite (docs, HTML, Markdown, PDF, sheets, slides) — SigmaOS office-document suite meta-component — docs, HTML, Markdown, PDF, sheets, slides
