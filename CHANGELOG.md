# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.3](https://github.com/oxibus/can-dbc-pest/compare/v0.8.2...v0.8.3) - 2026-12-27

### Fixed

- parse attribute values of node to environment variable relations ([#48](https://github.com/oxibus/can-dbc-pest/pull/48))

## [0.8.2](https://github.com/oxibus/can-dbc-pest/compare/v0.8.1...v0.8.2) - 2026-12-27

### Fixed

- allow fractional initial values of environment variables ([#46](https://github.com/oxibus/can-dbc-pest/pull/46))

### Other

- [pre-commit.ci] pre-commit autoupdate ([#45](https://github.com/oxibus/can-dbc-pest/pull/45))

## [0.8.1](https://github.com/oxibus/can-dbc-pest/compare/v0.8.0...v0.8.1) - 2026-07-15

### Other

- update clippy, fmt, just ([#43](https://github.com/oxibus/can-dbc-pest/pull/43))
- *(deps)* bump codecov/codecov-action from 6 to 7 in the all-actions-version-updates group ([#40](https://github.com/oxibus/can-dbc-pest/pull/40))

## [0.8.0](https://github.com/oxibus/can-dbc-pest/compare/v0.7.2...v0.8.0) - 2026-05-11

### Other

- Fix parsing of environment variables with multiple access nodes ([#37](https://github.com/oxibus/can-dbc-pest/pull/37))
- Bump to Pest 2.8.6 which has a slightly different Debug output ([#37](https://github.com/oxibus/can-dbc-pest/pull/37))
- *(deps)* bump the all-actions-version-updates group across 1 directory with 2 updates ([#36](https://github.com/oxibus/can-dbc-pest/pull/36))

## [0.7.2](https://github.com/oxibus/can-dbc-pest/compare/v0.7.1...v0.7.2) - 2026-01-21

### Other

- [pre-commit.ci] pre-commit autoupdate ([#33](https://github.com/oxibus/can-dbc-pest/pull/33))
- adjust whitespace rules ([#34](https://github.com/oxibus/can-dbc-pest/pull/34))
- rework testing framework, minor cleanups ([#32](https://github.com/oxibus/can-dbc-pest/pull/32))
- update snapshot handling and improve justfile commands ([#31](https://github.com/oxibus/can-dbc-pest/pull/31))
- *(deps)* bump actions/checkout from 5 to 6 in the all-actions-version-updates group ([#30](https://github.com/oxibus/can-dbc-pest/pull/30))

## [0.7.1](https://github.com/oxibus/can-dbc-pest/compare/v0.7.0...v0.7.1) - 2025-11-10

### Fixed

- allow empty lines and comments before signals ([#27](https://github.com/oxibus/can-dbc-pest/pull/27))

## [0.7.0](https://github.com/oxibus/can-dbc-pest/compare/v0.6.1...v0.7.0) - 2025-11-09

### Added

- [**breaking**] parse signals as part of messages ([#25](https://github.com/oxibus/can-dbc-pest/pull/25))

## [0.6.1](https://github.com/oxibus/can-dbc-pest/compare/v0.6.0...v0.6.1) - 2025-11-01

### Fixed

- remove unused ident from attr_def ([#23](https://github.com/oxibus/can-dbc-pest/pull/23))

## [0.6.0](https://github.com/oxibus/can-dbc-pest/compare/v0.5.1...v0.6.0) - 2025-10-28

### Other

- [**breaking**] update rules and spans in multiple snap files for consistency ([#21](https://github.com/oxibus/can-dbc-pest/pull/21))

## [0.5.1](https://github.com/oxibus/can-dbc-pest/compare/v0.5.0...v0.5.1) - 2025-10-26

### Other

- change `value_pair` from `int` to `uint` in multiplex definitions

## [0.5.0](https://github.com/oxibus/can-dbc-pest/compare/v0.4.0...v0.5.0) - 2025-10-25

### Other

- [**breaking**] update access type in env variable definitions ([#18](https://github.com/oxibus/can-dbc-pest/pull/18))

## [0.4.0](https://github.com/oxibus/can-dbc-pest/compare/v0.3.0...v0.4.0) - 2025-10-23

### Other

- [**breaking**] more structure cleanups ([#16](https://github.com/oxibus/can-dbc-pest/pull/16))

## [0.3.0](https://github.com/oxibus/can-dbc-pest/compare/v0.2.3...v0.3.0) - 2025-10-21

### Other

- [**breaking**] update more rules for consistency ([#15](https://github.com/oxibus/can-dbc-pest/pull/15))
- [**breaking**] update rule names for clarity ([#13](https://github.com/oxibus/can-dbc-pest/pull/13))

## [0.2.3](https://github.com/oxibus/can-dbc-pest/compare/v0.2.2...v0.2.3) - 2025-10-20

### Other

- re-publish pest error and pair types

## [0.2.2](https://github.com/oxibus/can-dbc-pest/compare/v0.2.1...v0.2.2) - 2025-10-20

### Added

- re-publish Pest parser, docs

## [0.2.1](https://github.com/oxibus/can-dbc-pest/compare/v0.2.0...v0.2.1) - 2025-10-13

### Other

- space linting
- fix parse case, use test_each_file ([#6](https://github.com/oxibus/can-dbc-pest/pull/6))

## [0.2.0](https://github.com/oxibus/can-dbc-pest/compare/v0.1.1...v0.2.0) - 2025-10-07

### Fixed

- improve pest, pass opendbc ([#4](https://github.com/oxibus/can-dbc-pest/pull/4))

## [0.1.1](https://github.com/oxibus/can-dbc-pest/compare/v0.1.0...v0.1.1) - 2025-10-06

### Other

- enable release-plz CI ([#2](https://github.com/oxibus/can-dbc-pest/pull/2))
