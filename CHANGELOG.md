# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/danieleades/monzo-lib/compare/v0.7.1...v0.8.0) - 2027-01-02

### Added

- [**breaking**] replace chrono with jiff ([#249](https://github.com/danieleades/monzo-lib/pull/249))

### Fixed

- send feed items as a form and accept the reply ([#296](https://github.com/danieleades/monzo-lib/pull/296))
- expand the merchant of a single transaction ([#297](https://github.com/danieleades/monzo-lib/pull/297))
- leave secrets out of the debug output ([#300](https://github.com/danieleades/monzo-lib/pull/300))
- *(ci)* run the PR title check on pull_request ([#295](https://github.com/danieleades/monzo-lib/pull/295))

### Other

- *(deps)* mark breaking updates of public dependencies as breaking ([#303](https://github.com/danieleades/monzo-lib/pull/303))
- *(deps)* don't automerge breaking jiff updates ([#302](https://github.com/danieleades/monzo-lib/pull/302))
- *(deps)* update taiki-e/install-action digest ([#294](https://github.com/danieleades/monzo-lib/pull/294))
- *(deps)* update rust crate reqwest to v0.13.6 ([#293](https://github.com/danieleades/monzo-lib/pull/293))
- *(deps)* update taiki-e/install-action digest ([#291](https://github.com/danieleades/monzo-lib/pull/291))
- *(deps)* update dependency rust to nightly-2027-01-01 ([#292](https://github.com/danieleades/monzo-lib/pull/292))
- *(deps)* update rust crate thiserror to v2.0.27 ([#290](https://github.com/danieleades/monzo-lib/pull/290))
- *(deps)* update taiki-e/install-action digest ([#289](https://github.com/danieleades/monzo-lib/pull/289))
- *(deps)* update rust crate tokio to v1.55.1 ([#288](https://github.com/danieleades/monzo-lib/pull/288))
- *(deps)* update taiki-e/install-action digest ([#287](https://github.com/danieleades/monzo-lib/pull/287))
- *(deps)* update taiki-e/install-action digest ([#286](https://github.com/danieleades/monzo-lib/pull/286))
- *(deps)* update amannn/action-semantic-pull-request digest to b0fd9c2 ([#284](https://github.com/danieleades/monzo-lib/pull/284))
- *(deps)* update taiki-e/install-action digest ([#285](https://github.com/danieleades/monzo-lib/pull/285))
- *(deps)* update marcoieni/release-plz-action digest to 657f8e1 ([#283](https://github.com/danieleades/monzo-lib/pull/283))
- *(deps)* update rust crate thiserror to v2.0.24 ([#282](https://github.com/danieleades/monzo-lib/pull/282))
- *(deps)* update taiki-e/install-action digest ([#281](https://github.com/danieleades/monzo-lib/pull/281))
- *(deps)* update rust crate thiserror to v2.0.23 ([#280](https://github.com/danieleades/monzo-lib/pull/280))
- *(deps)* update rust crate thiserror to v2.0.22 ([#279](https://github.com/danieleades/monzo-lib/pull/279))
- *(deps)* update taiki-e/install-action digest ([#278](https://github.com/danieleades/monzo-lib/pull/278))
- *(deps)* update taiki-e/install-action digest ([#277](https://github.com/danieleades/monzo-lib/pull/277))
- *(deps)* update codecov/codecov-action digest to 84b9289 ([#276](https://github.com/danieleades/monzo-lib/pull/276))
- *(deps)* update taiki-e/install-action digest ([#274](https://github.com/danieleades/monzo-lib/pull/274))
- *(deps)* update taiki-e/install-action digest ([#265](https://github.com/danieleades/monzo-lib/pull/265))
- *(deps)* update dtolnay/rust-toolchain digest ([#263](https://github.com/danieleades/monzo-lib/pull/263))
- *(deps)* update marcoieni/release-plz-action digest to 9e6a522 ([#264](https://github.com/danieleades/monzo-lib/pull/264))
- *(deps)* lock file maintenance ([#273](https://github.com/danieleades/monzo-lib/pull/273))
- *(deps)* update dependency rust to nightly-2026-12-01 ([#262](https://github.com/danieleades/monzo-lib/pull/262))
- *(deps)* update rust crate jiff to v1.0.3 ([#261](https://github.com/danieleades/monzo-lib/pull/261))
- *(deps)* remove unused MPL-2.0 from cargo-deny license allowlist ([#260](https://github.com/danieleades/monzo-lib/pull/260))
- *(deps)* lock file maintenance ([#259](https://github.com/danieleades/monzo-lib/pull/259))
- *(deps)* update rust crate clap to v4.6.10 ([#252](https://github.com/danieleades/monzo-lib/pull/252))
- *(deps)* update embarkstudios/cargo-deny-action digest to bb119f7 ([#258](https://github.com/danieleades/monzo-lib/pull/258))
- *(deps)* update taiki-e/install-action digest ([#257](https://github.com/danieleades/monzo-lib/pull/257))
- *(deps)* update taiki-e/install-action digest ([#256](https://github.com/danieleades/monzo-lib/pull/256))
- *(deps)* update embarkstudios/cargo-deny-action digest to 81891ab ([#255](https://github.com/danieleades/monzo-lib/pull/255))
- *(deps)* update amannn/action-semantic-pull-request digest to 66e7292 ([#254](https://github.com/danieleades/monzo-lib/pull/254))
- *(deps)* lock file maintenance ([#253](https://github.com/danieleades/monzo-lib/pull/253))
- *(deps)* update taiki-e/install-action digest ([#251](https://github.com/danieleades/monzo-lib/pull/251))
- *(deps)* update embarkstudios/cargo-deny-action digest to 17aeb3c ([#245](https://github.com/danieleades/monzo-lib/pull/245))
- *(deps)* update taiki-e/install-action digest ([#244](https://github.com/danieleades/monzo-lib/pull/244))
- *(deps)* update rust crate clap to v4.6.8 ([#246](https://github.com/danieleades/monzo-lib/pull/246))
- *(deps)* update amannn/action-semantic-pull-request digest to c5e23b7 ([#247](https://github.com/danieleades/monzo-lib/pull/247))
- *(deps)* ignore chrono unmaintained advisory ([#250](https://github.com/danieleades/monzo-lib/pull/250))
- *(deps)* update embarkstudios/cargo-deny-action digest to 70f8153 ([#243](https://github.com/danieleades/monzo-lib/pull/243))
- *(deps)* lock file maintenance ([#242](https://github.com/danieleades/monzo-lib/pull/242))
- *(deps)* update taiki-e/install-action digest ([#241](https://github.com/danieleades/monzo-lib/pull/241))
- *(deps)* update dtolnay/rust-toolchain digest ([#240](https://github.com/danieleades/monzo-lib/pull/240))
- *(deps)* update taiki-e/install-action digest ([#238](https://github.com/danieleades/monzo-lib/pull/238))

## [0.7.1](https://github.com/danieleades/monzo-lib/compare/v0.7.0...v0.7.1) - 2026-11-09

### Other

- *(ci)* use a PAT for release-plz ([#237](https://github.com/danieleades/monzo-lib/pull/237))
- *(deps)* stop pinning dev-dependencies ([#236](https://github.com/danieleades/monzo-lib/pull/236))
- *(deps)* update dependency rust to nightly-2026-11-09 ([#230](https://github.com/danieleades/monzo-lib/pull/230))
- *(deps)* pin dependencies ([#235](https://github.com/danieleades/monzo-lib/pull/235))
- *(ci)* simplify Renovate config and gate merges on ci-success ([#234](https://github.com/danieleades/monzo-lib/pull/234))
- *(deps)* update actions/checkout action to v7 ([#226](https://github.com/danieleades/monzo-lib/pull/226))
- *(deps)* update rust patch updates ([#229](https://github.com/danieleades/monzo-lib/pull/229))
- *(deps)* update dependency rust to nightly-2026-08-20 ([#228](https://github.com/danieleades/monzo-lib/pull/228))
- *(deps)* update rust crate tokio to v1.53.1 ([#225](https://github.com/danieleades/monzo-lib/pull/225))
- *(ci)* migrate from Dependabot to Renovate ([#222](https://github.com/danieleades/monzo-lib/pull/222))
- *(deps)* bump reqwest in the patch-updates group ([#212](https://github.com/danieleades/monzo-lib/pull/212))

## [0.7.0](https://github.com/danieleades/monzo-lib/compare/v0.6.1...v0.7.0) - 2026-04-25

### Fixed

- add missing transaction decline reason ([#205](https://github.com/danieleades/monzo-lib/pull/205)) ([#206](https://github.com/danieleades/monzo-lib/pull/206))

### Other

- *(deps)* bump reqwest to 0.13 ([#211](https://github.com/danieleades/monzo-lib/pull/211))
- *(deps)* bump rand from 0.9.4 to 0.10.1 ([#201](https://github.com/danieleades/monzo-lib/pull/201))
- bump rust edition from 2021 to 2024 ([#210](https://github.com/danieleades/monzo-lib/pull/210))
- *(deps)* bump amannn/action-semantic-pull-request from 5 to 6 ([#197](https://github.com/danieleades/monzo-lib/pull/197))
- *(deps)* bump codecov/codecov-action from 5 to 6 ([#198](https://github.com/danieleades/monzo-lib/pull/198))
- *(deps)* bump the patch-updates group across 1 directory with 3 updates ([#208](https://github.com/danieleades/monzo-lib/pull/208))
- *(deps)* bump tokio from 1.50.0 to 1.52.1 ([#204](https://github.com/danieleades/monzo-lib/pull/204))
- *(deps)* bump rand from 0.9.2 to 0.9.3 ([#202](https://github.com/danieleades/monzo-lib/pull/202))
- *(deps)* bump actions/checkout from 4 to 6 ([#199](https://github.com/danieleades/monzo-lib/pull/199))
- *(deps)* bump tokio from 1.49.0 to 1.50.0 ([#192](https://github.com/danieleades/monzo-lib/pull/192))
- *(deps)* bump clap from 4.5.60 to 4.6.0 ([#194](https://github.com/danieleades/monzo-lib/pull/194))
- *(deps)* bump quinn-proto from 0.11.10 to 0.11.14 ([#193](https://github.com/danieleades/monzo-lib/pull/193))
- *(deps)* bump the patch-updates group with 2 updates ([#191](https://github.com/danieleades/monzo-lib/pull/191))
- *(deps)* bump bytes from 1.10.1 to 1.11.1 ([#189](https://github.com/danieleades/monzo-lib/pull/189))
- *(deps)* bump the patch-updates group with 4 updates ([#188](https://github.com/danieleades/monzo-lib/pull/188))

## [0.6.1](https://github.com/danieleades/monzo-lib/compare/v0.6.0...v0.6.1) - 2026-01-31

### Added

- add support for uk loans ([#187](https://github.com/danieleades/monzo-lib/pull/187))

### Fixed

- *(ci)* update dependabot auto-merge job to use squash merges ([#183](https://github.com/danieleades/monzo-lib/pull/183))

### Other

- *(deps)* bump the patch-updates group across 1 directory with 3 updates ([#186](https://github.com/danieleades/monzo-lib/pull/186))
- *(deps)* bump reqwest from 0.12.24 to 0.12.28 ([#180](https://github.com/danieleades/monzo-lib/pull/180))
- *(deps)* bump tokio from 1.48.0 to 1.49.0 ([#182](https://github.com/danieleades/monzo-lib/pull/182))

## [0.6.0](https://github.com/danieleades/monzo-lib/compare/v0.5.0...v0.6.0) - 2025-12-03

### Fixed

- adds missing transaction decline reason ([#178](https://github.com/danieleades/monzo-lib/pull/178))

## [0.5.0](https://github.com/danieleades/monzo-lib/compare/v0.4.6...v0.5.0) - 2025-12-03

### Added

- [**breaking**] add support for flex and rewards account types ([#176](https://github.com/danieleades/monzo-lib/pull/176))

### Fixed

- *(ci)* update license requirements for cargo deny ([#166](https://github.com/danieleades/monzo-lib/pull/166))

### Other

- little bit of tidying ([#177](https://github.com/danieleades/monzo-lib/pull/177))
- *(deps)* bump tokio from 1.47.1 to 1.48.0 ([#172](https://github.com/danieleades/monzo-lib/pull/172))
- *(deps)* bump the patch-updates group across 1 directory with 10 updates ([#174](https://github.com/danieleades/monzo-lib/pull/174))
- *(deps)* bump the patch-updates group with 4 updates ([#170](https://github.com/danieleades/monzo-lib/pull/170))
- *(deps)* bump tokio from 1.46.1 to 1.47.1 ([#169](https://github.com/danieleades/monzo-lib/pull/169))
- *(deps)* bump the patch-updates group with 4 updates ([#168](https://github.com/danieleades/monzo-lib/pull/168))
- *(deps)* bump the patch-updates group with 2 updates ([#164](https://github.com/danieleades/monzo-lib/pull/164))
- *(deps)* bump tokio from 1.45.1 to 1.46.0 ([#165](https://github.com/danieleades/monzo-lib/pull/165))
- *(deps)* bump the patch-updates group with 2 updates ([#163](https://github.com/danieleades/monzo-lib/pull/163))
- *(deps)* bump the patch-updates group across 1 directory with 3 updates ([#162](https://github.com/danieleades/monzo-lib/pull/162))
- *(deps)* bump tokio from 1.44.1 to 1.45.1 ([#160](https://github.com/danieleades/monzo-lib/pull/160))

## [0.4.6](https://github.com/danieleades/monzo-lib/compare/v0.4.5...v0.4.6) - 2025-04-05

### Added

- use rustls tls ([#156](https://github.com/danieleades/monzo-lib/pull/156))

### Fixed

- *(ci)* fix the name of the CI runners ([#136](https://github.com/danieleades/monzo-lib/pull/136))

### Other

- Merge pull request #150 from danieleades/dependabot/cargo/patch-updates-c89dced416
- Merge pull request #151 from danieleades/dependabot/cargo/ring-0.17.13
- *(deps)* bump tokio from 1.43.0 to 1.44.1
- add funding info ([#149](https://github.com/danieleades/monzo-lib/pull/149))
- *(ci)* tidying of workflow files and minor refactoring ([#148](https://github.com/danieleades/monzo-lib/pull/148))
- *(docs)* update CI badge in readme ([#147](https://github.com/danieleades/monzo-lib/pull/147))
- *(deps)* bump rand from 0.8.5 to 0.9.0 ([#143](https://github.com/danieleades/monzo-lib/pull/143))
- *(lint)* remove unnecessary semicolon ([#146](https://github.com/danieleades/monzo-lib/pull/146))
- *(deps)* bump openssl from 0.10.68 to 0.10.70
- *(deps)* bump the patch-updates group with 3 updates
- address cargo-deny warnings ([#142](https://github.com/danieleades/monzo-lib/pull/142))
- *(deps)* bump tokio from 1.41.1 to 1.42.0
- *(deps)* bump codecov/codecov-action from 4 to 5 ([#132](https://github.com/danieleades/monzo-lib/pull/132))
- *(deps)* bump tokio from 1.40.0 to 1.41.1
- *(deps)* bump the patch-updates group across 1 directory with 5 updates
- *(deps)* bump thiserror from 1.0.63 to 2.0.3
- address clippy warnings ([#135](https://github.com/danieleades/monzo-lib/pull/135))
- *(ci)* refactor CI to parse MSRV from cargo.toml ([#134](https://github.com/danieleades/monzo-lib/pull/134))
- address missing backticks and spelling errors ([#124](https://github.com/danieleades/monzo-lib/pull/124))
- *(deps)* bump the patch-updates group with 2 updates
- *(deps)* bump tokio from 1.39.3 to 1.40.0

## [0.4.5](https://github.com/danieleades/monzo-lib/compare/v0.4.4...v0.4.5) - 2024-08-23

### Fixed
- fix cargo deny warnings ([#119](https://github.com/danieleades/monzo-lib/pull/119))
- fix dependabot automerge ([#75](https://github.com/danieleades/monzo-lib/pull/75))

### Other
- *(ci)* add auto-release workflow ([#120](https://github.com/danieleades/monzo-lib/pull/120))
- Bump EmbarkStudios/cargo-deny-action from 1 to 2 ([#118](https://github.com/danieleades/monzo-lib/pull/118))
- Merge pull request [#112](https://github.com/danieleades/monzo-lib/pull/112) from danieleades/dependabot/cargo/serde_json-1.0.119
- Merge pull request [#111](https://github.com/danieleades/monzo-lib/pull/111) from danieleades/dependabot/cargo/reqwest-0.12.5
- Bump reqwest from 0.12.4 to 0.12.5
- Bump tokio from 1.37.0 to 1.38.0 ([#109](https://github.com/danieleades/monzo-lib/pull/109))
- Merge pull request [#105](https://github.com/danieleades/monzo-lib/pull/105) from danieleades/dependabot/cargo/serde_json-1.0.117
- Merge pull request [#107](https://github.com/danieleades/monzo-lib/pull/107) from danieleades/dependabot/cargo/thiserror-1.0.61
- Bump thiserror from 1.0.59 to 1.0.61
- Bump erased-serde from 0.4.4 to 0.4.5
- Bump serde_json from 1.0.115 to 1.0.116
- Bump serde from 1.0.197 to 1.0.199
- Merge pull request [#104](https://github.com/danieleades/monzo-lib/pull/104) from danieleades/dependabot/cargo/thiserror-1.0.59
- Bump reqwest from 0.12.2 to 0.12.4
- Bump chrono from 0.4.37 to 0.4.38
- Bump h2 from 0.4.3 to 0.4.4
- address unused code warnings ([#98](https://github.com/danieleades/monzo-lib/pull/98))
- update deps and add codecov token ([#97](https://github.com/danieleades/monzo-lib/pull/97))
- bump 'reqwest' dependency ([#96](https://github.com/danieleades/monzo-lib/pull/96))
- Bump mio from 0.8.10 to 0.8.11
- update lockfile ([#94](https://github.com/danieleades/monzo-lib/pull/94))
- ensure all public futures are 'Send' ([#88](https://github.com/danieleades/monzo-lib/pull/88))
- Bump codecov/codecov-action from 3 to 4
- Merge pull request [#83](https://github.com/danieleades/monzo-lib/pull/83) from danieleades/dependabot/cargo/chrono-0.4.33
- Bump chrono from 0.4.31 to 0.4.33
- Bump serde from 1.0.195 to 1.0.196
- Merge pull request [#84](https://github.com/danieleades/monzo-lib/pull/84) from danieleades/dependabot/cargo/clap-4.4.18
- Bump clap from 4.4.14 to 4.4.18
- Bump h2 from 0.3.22 to 0.3.24
- require status checks to pass before automerging dependabot PRs ([#80](https://github.com/danieleades/monzo-lib/pull/80))
- Merge pull request [#72](https://github.com/danieleades/monzo-lib/pull/72) from danieleades/dependabot/cargo/tokio-1.35.1
- Bump tokio from 1.35.0 to 1.35.1
- Merge pull request [#78](https://github.com/danieleades/monzo-lib/pull/78) from danieleades/dependabot/cargo/clap-4.4.14
- Bump clap from 4.4.11 to 4.4.14
- Bump serde_json from 1.0.108 to 1.0.111
- Bump thiserror from 1.0.50 to 1.0.56
- use generics in traits rather than 'dyn traits' ([#64](https://github.com/danieleades/monzo-lib/pull/64))
- bump deps ([#69](https://github.com/danieleades/monzo-lib/pull/69))
- add coverage badge ([#63](https://github.com/danieleades/monzo-lib/pull/63))
- add cargo-deny to CI ([#59](https://github.com/danieleades/monzo-lib/pull/59))
- Bump actions/checkout from 3 to 4 ([#60](https://github.com/danieleades/monzo-lib/pull/60))
- Update ci ([#61](https://github.com/danieleades/monzo-lib/pull/61))
- inline 'format' args ([#58](https://github.com/danieleades/monzo-lib/pull/58))
- Update clap requirement from 3.0.0 to 4.0.4 ([#55](https://github.com/danieleades/monzo-lib/pull/55))
- move clippy msrv config to 'cargo.toml' ([#56](https://github.com/danieleades/monzo-lib/pull/56))
- apply clippy linting ([#53](https://github.com/danieleades/monzo-lib/pull/53))
- Bump codecov/codecov-action from 2 to 3 ([#52](https://github.com/danieleades/monzo-lib/pull/52))
- Add transaction decline reason 'Authentication rejected by cardholder' ([#51](https://github.com/danieleades/monzo-lib/pull/51))
- small updates to CI script ([#40](https://github.com/danieleades/monzo-lib/pull/40))
- use llvm-cov ([#50](https://github.com/danieleades/monzo-lib/pull/50))
- Bump actions/checkout from 2 to 3 ([#48](https://github.com/danieleades/monzo-lib/pull/48))
- ensure all futures are 'Send' ([#47](https://github.com/danieleades/monzo-lib/pull/47))
- move responsibility for knowing url base to client ([#45](https://github.com/danieleades/monzo-lib/pull/45))
- address some 'nursery' lints ([#46](https://github.com/danieleades/monzo-lib/pull/46))
- add basic logging to http requests ([#42](https://github.com/danieleades/monzo-lib/pull/42))
- address pedantic lints in examples ([#43](https://github.com/danieleades/monzo-lib/pull/43))
- Update clap requirement from =3.0.0-rc.9 to 3.0.0 ([#39](https://github.com/danieleades/monzo-lib/pull/39))
