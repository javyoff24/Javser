# Part 19 — Javser Package Manager

Part 19 introduces project manifests, a lockfile, local package installation, and a configurable HTTPS package registry.

## Create a project

```sh
javser init my_api
```

This creates `javser.toml`, `javser.lock`, and `src/main.jvs`.

## Install local packages

A local package is either a single `.jvs` file or a directory containing `lib.jvs`.

```sh
javser install helpers ./shared/lib.jvs
javser packages
javser remove helpers
```

Installed source is copied to `packages/<name>/0.0.0-local/lib.jvs`. The manifest records the local path and the lockfile records its SHA-256 checksum.

## Registry packages

There is no assumed public Javser registry. Configure a trusted registry explicitly:

```toml
[registries]
default = "https://packages.example.org"
```

The registry must implement this small protocol:

- `GET /<package>/<version>.json`
- `GET /<package>/latest.json` for updates

Metadata is JSON with `version` (SemVer), `download` (HTTPS URL to a single UTF-8 `.jvs` source file), and `sha256` (hex SHA-256 digest). Install with `javser install name@1.2.3`; update locked registry packages with `javser update`. Downloads are HTTPS-only, time-limited, and checksum-verified before writing.

## Lockfile and commands

`javser.lock` is JSON containing resolved versions, source URLs/paths, and SHA-256 checksums. Commit both `javser.toml` and `javser.lock` to source control.

Commands: `init`, `install`, `remove`, `update`, and `packages`.

## Current boundaries

Packages are single source files, not archives. Registry metadata is a deliberately small custom protocol; no central registry service is hosted by this repository. Dependency installation does not yet rewrite Javser imports or isolate package namespaces; import the installed source file by its path where needed. Registry packages are trusted executable source: only use registries and packages you trust. Registry signatures, transitive dependency solving, platform-specific binaries, and semantic compatibility resolution are future work.
