# Horizon Clean

An unofficial fork of [Horizon](https://github.com/horizon-rust/horizon), Minecraft: Java Edition 26.4.1 rewritten in Rust, with all telemetry and every contact with Horizon's servers removed, and an Exploit Preventer on by default. Not affiliated with the Horizon project, Mojang or Microsoft.

You need your own copy of Minecraft: Java Edition. There are no downloads: everyone builds it from this source.

- **[FORK.md](FORK.md)**: what this fork changes, what still uses the network, and how to build and update it.
- **[FORK-AGENTS.md](FORK-AGENTS.md)**: for contributors and coding agents. Read it before `AGENTS.md`.

```sh
git clone https://github.com/YKKULTRA/horizon-clean
cd horizon-clean
bash CLEAN_BUILD.sh
bash PACKAGE_CLEAN.sh
../dist/horizon-clean/run-clean
```

After that, **Update** on the launcher's Versions page builds the newest version for you.

The rest of the documentation here (`docs/`, `launcher/README.md`, `CONTRIBUTING.md`) is upstream's. Where it describes downloads, a mod registry, data collection, cosmetics or an official server, this fork has none, and FORK.md says what it does instead. For upstream's own builds, website and community, see [their repository](https://github.com/horizon-rust/horizon).

Licence: [GNU LGPL, version 3 or later](LICENSE), like upstream.
