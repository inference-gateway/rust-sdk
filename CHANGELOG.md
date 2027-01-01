# Changelog

All notable changes to this project will be documented in this file.

## [0.39.0](https://github.com/inference-gateway/rust-sdk/compare/0.38.0...0.39.0) (2027-01-01)

### ✨ Features

* sync generated types with schemas v1.22.0 ([#243](https://github.com/inference-gateway/rust-sdk/issues/243)) ([baaf171](https://github.com/inference-gateway/rust-sdk/commit/baaf1716b58654b71d8376fe02b4ad2b6e9fcf52))

## [0.38.0](https://github.com/inference-gateway/rust-sdk/compare/0.37.1...0.38.0) (2027-01-01)

### ✨ Features

* sync generated types with schemas v1.19.0 ([#239](https://github.com/inference-gateway/rust-sdk/issues/239)) ([e96c614](https://github.com/inference-gateway/rust-sdk/commit/e96c614a627b5f3b3bf049241191da8e75acef34))
* sync generated types with schemas v1.21.0 ([#242](https://github.com/inference-gateway/rust-sdk/issues/242)) ([a95d2c7](https://github.com/inference-gateway/rust-sdk/commit/a95d2c7702a94db7f3e0c01312bb35b305c2b089))

### 👷 CI

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#237](https://github.com/inference-gateway/rust-sdk/issues/237)) ([ab8108e](https://github.com/inference-gateway/rust-sdk/commit/ab8108eaf779d98daf6a2189aa7e7db5a322acd4))
* **deps:** bump actions/create-github-app-token ([#241](https://github.com/inference-gateway/rust-sdk/issues/241)) ([6b7ca24](https://github.com/inference-gateway/rust-sdk/commit/6b7ca24de047c1be1532024591218abb86e16735))
* **deps:** bump actions/setup-node ([#233](https://github.com/inference-gateway/rust-sdk/issues/233)) ([4b39dfe](https://github.com/inference-gateway/rust-sdk/commit/4b39dfe8785fc1714c1c8898831612aef4ff3d02))
* **deps:** bump the cargo group with 3 updates ([#235](https://github.com/inference-gateway/rust-sdk/issues/235)) ([9f423b0](https://github.com/inference-gateway/rust-sdk/commit/9f423b0e94a0686dd809c57c389c8fa3132fe2e3))
* **deps:** bump the cargo group with 3 updates ([#240](https://github.com/inference-gateway/rust-sdk/issues/240)) ([635dc4c](https://github.com/inference-gateway/rust-sdk/commit/635dc4c2bbf8cf460d151668507aa9d95b365cdb))
* **deps:** bump tokio from 1.54.1 to 1.54.2 in the cargo group ([#236](https://github.com/inference-gateway/rust-sdk/issues/236)) ([5515b9d](https://github.com/inference-gateway/rust-sdk/commit/5515b9d1d595338a705ce7f258ae0d35bf3ccc28))
* **release:** bump semantic-release to 26.0.1 on node 26 ([#234](https://github.com/inference-gateway/rust-sdk/issues/234)) ([90b6eb0](https://github.com/inference-gateway/rust-sdk/commit/90b6eb068ff6e386ac15e6fe010acfe39dda4776))
* set up orchestrators from repos.yaml ([#238](https://github.com/inference-gateway/rust-sdk/issues/238)) ([0a4dbc5](https://github.com/inference-gateway/rust-sdk/commit/0a4dbc5c22a66d70a97cf15f767d7e1e95e0eebd))

## [0.37.1](https://github.com/inference-gateway/rust-sdk/compare/0.37.0...0.37.1) (2026-12-07)

### ♻️ Improvements

* bump rust-toolchain to 1.100.1 ([#229](https://github.com/inference-gateway/rust-sdk/issues/229)) ([38d5d45](https://github.com/inference-gateway/rust-sdk/commit/38d5d45008183e6a3444d1b3c1a258eeddd852dd)), closes [#228](https://github.com/inference-gateway/rust-sdk/issues/228)
* **client:** extract pure SSE frame parser from sse_stream ([#231](https://github.com/inference-gateway/rust-sdk/issues/231)) ([93ff077](https://github.com/inference-gateway/rust-sdk/commit/93ff0779b46ed18c67b8b32af869bc17c0f68d76))
* **client:** extract shared url, auth and status helpers ([#232](https://github.com/inference-gateway/rust-sdk/issues/232)) ([84a1571](https://github.com/inference-gateway/rust-sdk/commit/84a1571c36d7b98fa6cbb67c400295f4c9df5102))
* **client:** route list_models calls through ListModelsQuery ([#230](https://github.com/inference-gateway/rust-sdk/issues/230)) ([f50f293](https://github.com/inference-gateway/rust-sdk/commit/f50f2931ad5c73a0f304025d516bbc9ea6ae1a8a)), closes [#226](https://github.com/inference-gateway/rust-sdk/issues/226)

### 🔧 Miscellaneous

* **deps:** bump flox dependencies to latest ([#223](https://github.com/inference-gateway/rust-sdk/issues/223)) ([c88786d](https://github.com/inference-gateway/rust-sdk/commit/c88786d54414756fdae66bd73b27178c05afb414))
* sync generated types with schemas v1.17.1 ([#224](https://github.com/inference-gateway/rust-sdk/issues/224)) ([cf1569f](https://github.com/inference-gateway/rust-sdk/commit/cf1569faf753153f65044cdd93e4284cdd76f48c))

## [0.37.0](https://github.com/inference-gateway/rust-sdk/compare/0.36.0...0.37.0) (2026-12-05)

### ✨ Features

* **client:** combine include metadata with the modality filters on list_models ([#222](https://github.com/inference-gateway/rust-sdk/issues/222)) ([26b39f3](https://github.com/inference-gateway/rust-sdk/commit/26b39f399b774ed0f005fe1f4ed1fb97b6f6daff))

## [0.36.0](https://github.com/inference-gateway/rust-sdk/compare/0.35.0...0.36.0) (2026-12-05)

### ✨ Features

* sync schemas v1.17.0 and filter models by modality ([#220](https://github.com/inference-gateway/rust-sdk/issues/220)) ([718e34f](https://github.com/inference-gateway/rust-sdk/commit/718e34f0ecbd289b8c2e90d026bedf539015a3bf))

## [0.35.0](https://github.com/inference-gateway/rust-sdk/compare/0.34.0...0.35.0) (2026-12-05)

### ✨ Features

* sync generated types with schemas v1.15.1 ([#218](https://github.com/inference-gateway/rust-sdk/issues/218)) ([034bba9](https://github.com/inference-gateway/rust-sdk/commit/034bba936aebe476c929c06b87922b4dc1a00846))
* sync schemas v1.16.0 and add create_transcription ([#219](https://github.com/inference-gateway/rust-sdk/issues/219)) ([71cac7d](https://github.com/inference-gateway/rust-sdk/commit/71cac7d16e33adf48daf4121707f8aad3bffa3b1))

### 👷 CI

* **deps:** bump actions/create-github-app-token ([#216](https://github.com/inference-gateway/rust-sdk/issues/216)) ([529d46b](https://github.com/inference-gateway/rust-sdk/commit/529d46b542933d965ac57170b1810ef03cc7cc70))
* **deps:** bump anyhow from 1.0.104 to 1.0.105 in the cargo group ([#217](https://github.com/inference-gateway/rust-sdk/issues/217)) ([9abfb32](https://github.com/inference-gateway/rust-sdk/commit/9abfb3227d9238b31bb789724dec666a13e13e31))

## [0.34.0](https://github.com/inference-gateway/rust-sdk/compare/0.33.1...0.34.0) (2026-11-17)

### ✨ Features

* **examples:** add audio example for speech, sfx and music ([#214](https://github.com/inference-gateway/rust-sdk/issues/214)) ([0332f35](https://github.com/inference-gateway/rust-sdk/commit/0332f355e7349d617ff4268f5612fceb6c958ca0))
* sync types with schemas v1.14.1 (nullable stop_reason, new stop reason) ([#215](https://github.com/inference-gateway/rust-sdk/issues/215)) ([1ce447a](https://github.com/inference-gateway/rust-sdk/commit/1ce447ad5c28d9da1ceb032e5ba0d1bbed5323fb))

### 🐛 Bug Fixes

* **examples:** correct gateway flag docs, stale toolchain pin, and MCP tool hint ([#212](https://github.com/inference-gateway/rust-sdk/issues/212)) ([55cfbcb](https://github.com/inference-gateway/rust-sdk/commit/55cfbcb622bcb8b82694ecc859bab087b2f3753a))

### 👷 CI

* set up orchestrators from repos.yaml ([#208](https://github.com/inference-gateway/rust-sdk/issues/208)) ([765cb19](https://github.com/inference-gateway/rust-sdk/commit/765cb1928dd2cc6da545503cb5028a0bbc17a1a6))

### 📚 Documentation

* **examples:** demonstrate list_models_with_include metadata in the list example ([#213](https://github.com/inference-gateway/rust-sdk/issues/213)) ([8ae6c86](https://github.com/inference-gateway/rust-sdk/commit/8ae6c86ef47d31bd3fef33d9fd396b540ac17cc2)), closes [#211](https://github.com/inference-gateway/rust-sdk/issues/211)

## [0.33.1](https://github.com/inference-gateway/rust-sdk/compare/0.33.0...0.33.1) (2026-11-16)

### 🐛 Bug Fixes

* **deps:** bump rustls to 0.23.46 to resolve security advisories ([#204](https://github.com/inference-gateway/rust-sdk/issues/204)) ([15e9e2e](https://github.com/inference-gateway/rust-sdk/commit/15e9e2e620e22a4d76b4d2357784a3cacc876338))

### 👷 CI

* align Dependabot schedule and grouping ([#205](https://github.com/inference-gateway/rust-sdk/issues/205)) ([e94a1d1](https://github.com/inference-gateway/rust-sdk/commit/e94a1d1ad013bd77136ee55f98bbc418ba7210b9))

### 📚 Documentation

* add Webwright and Mirelo providers to provider lists ([#207](https://github.com/inference-gateway/rust-sdk/issues/207)) ([7777e99](https://github.com/inference-gateway/rust-sdk/commit/7777e9960f8017a98352f79afb82602e02e60faf))

### 🔧 Miscellaneous

* **deps:** bump flox dependencies to latest ([#201](https://github.com/inference-gateway/rust-sdk/issues/201)) ([c47b377](https://github.com/inference-gateway/rust-sdk/commit/c47b377de12b469faaa23f9067ce7e4c32bbaca8))
* **deps:** bump flox dependencies to latest ([#203](https://github.com/inference-gateway/rust-sdk/issues/203)) ([873065d](https://github.com/inference-gateway/rust-sdk/commit/873065d10fa4799b22be1feea225d66112bb1f02))
* **deps:** bump rust-toolchain 1.95.0 -> 1.99.1 ([#202](https://github.com/inference-gateway/rust-sdk/issues/202)) ([2163460](https://github.com/inference-gateway/rust-sdk/commit/216346050da6028bfed83baaae53836c1c438791))

## [0.33.0](https://github.com/inference-gateway/rust-sdk/compare/0.32.1...0.33.0) (2026-11-15)

### ✨ Features

* sync schemas v1.14.0 and score a video with create_sfx ([#200](https://github.com/inference-gateway/rust-sdk/issues/200)) ([74329e3](https://github.com/inference-gateway/rust-sdk/commit/74329e36c09cee59c3f20903f9a92d7ffd121e49))

### 👷 CI

* **deps:** bump syn from 3.0.9 to 3.0.10 in the cargo group ([#199](https://github.com/inference-gateway/rust-sdk/issues/199)) ([b499e77](https://github.com/inference-gateway/rust-sdk/commit/b499e775c3b57a458b8b64b41df7d85266dcf281))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.308 -> 2.1.318 ([#198](https://github.com/inference-gateway/rust-sdk/issues/198)) ([f0e208a](https://github.com/inference-gateway/rust-sdk/commit/f0e208a3091ec11982678f8fbf6770d2b0d9add7))

## [0.32.1](https://github.com/inference-gateway/rust-sdk/compare/0.32.0...0.32.1) (2026-11-10)

### 👷 CI

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#197](https://github.com/inference-gateway/rust-sdk/issues/197)) ([16ee7a7](https://github.com/inference-gateway/rust-sdk/commit/16ee7a793d87e71b83e414088028beb55151836a))

## [0.32.0](https://github.com/inference-gateway/rust-sdk/compare/0.31.0...0.32.0) (2026-11-03)

### ✨ Features

* sync generated types with schemas v1.10.0 ([#196](https://github.com/inference-gateway/rust-sdk/issues/196)) ([2b27c91](https://github.com/inference-gateway/rust-sdk/commit/2b27c91dc5e6ceb9deff4d0ea05b763b077d6197))

## [0.31.0](https://github.com/inference-gateway/rust-sdk/compare/0.30.2...0.31.0) (2026-11-03)

### ✨ Features

* **client:** add create_decision for the OpenAI Decisions API (schemas v1.7.0) ([#195](https://github.com/inference-gateway/rust-sdk/issues/195)) ([694ec41](https://github.com/inference-gateway/rust-sdk/commit/694ec41a8747a953de16f6194214af021a073066))

## [0.30.2](https://github.com/inference-gateway/rust-sdk/compare/0.30.1...0.30.2) (2026-11-01)

### 👷 CI

* **deps:** bump the github-actions group with 2 updates ([#191](https://github.com/inference-gateway/rust-sdk/issues/191)) ([5db1a52](https://github.com/inference-gateway/rust-sdk/commit/5db1a52cfbcfa578a98c22b6a95be3f212a266d6))
* **deps:** bump tokio from 1.53.3 to 1.54.1 in the cargo group ([#192](https://github.com/inference-gateway/rust-sdk/issues/192)) ([ec2f552](https://github.com/inference-gateway/rust-sdk/commit/ec2f5521bdeb76bbe01ec6942cbed8a62e87f660))
* **release:** label issues and PRs shipped in an rc with rc ([#193](https://github.com/inference-gateway/rust-sdk/issues/193)) ([4a6fc71](https://github.com/inference-gateway/rust-sdk/commit/4a6fc71f0d2ac0a58af7ddbfd8f1949bfa5e45ee))

### 🔧 Miscellaneous

* sync generated types with schemas v1.6.0 ([#194](https://github.com/inference-gateway/rust-sdk/issues/194)) ([7728ee3](https://github.com/inference-gateway/rust-sdk/commit/7728ee3ee63accf80fc85f492d79996167a9fcb0))

## [0.30.1](https://github.com/inference-gateway/rust-sdk/compare/0.30.0...0.30.1) (2026-10-28)

### 👷 CI

* **deps:** bump tokio from 1.53.2 to 1.53.3 in the cargo group ([#189](https://github.com/inference-gateway/rust-sdk/issues/189)) ([296525f](https://github.com/inference-gateway/rust-sdk/commit/296525f2cfed826eb924310fbc8776b02777ddd2))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.296 -> 2.1.308 ([#190](https://github.com/inference-gateway/rust-sdk/issues/190)) ([e1941ff](https://github.com/inference-gateway/rust-sdk/commit/e1941ff94975fddfff280dcfc106e98ee2ee7d22))

## [0.30.0](https://github.com/inference-gateway/rust-sdk/compare/0.29.0...0.30.0) (2026-10-21)

### ✨ Features

* add deprecated include filter to model listing (sync schemas v1.4.1) ([#185](https://github.com/inference-gateway/rust-sdk/issues/185)) ([6c7d817](https://github.com/inference-gateway/rust-sdk/commit/6c7d817c2bed09b91d43bd25d1b85f64125c6e27))
* add WebWright provider with schemas v1.5.0 ([#188](https://github.com/inference-gateway/rust-sdk/issues/188)) ([4a2366c](https://github.com/inference-gateway/rust-sdk/commit/4a2366c83ae86e9801db4ae7563f42dcc0d8a043))

### 👷 CI

* **deps:** bump the cargo group with 2 updates ([#184](https://github.com/inference-gateway/rust-sdk/issues/184)) ([8dc64b9](https://github.com/inference-gateway/rust-sdk/commit/8dc64b985011206f6739d9a67b2804ef2117fca6))
* **deps:** bump the github-actions group with 2 updates ([#183](https://github.com/inference-gateway/rust-sdk/issues/183)) ([8e78f75](https://github.com/inference-gateway/rust-sdk/commit/8e78f75e3803d42fb15db1b974c7a23937f3be8e))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.289 -> 2.1.296 ([#186](https://github.com/inference-gateway/rust-sdk/issues/186)) ([8e7aee9](https://github.com/inference-gateway/rust-sdk/commit/8e7aee939f201ea5cb8b38813664b106bdc09fd3))
* **deps:** bump infer CLI v0.226.0 -> v0.231.1 ([#187](https://github.com/inference-gateway/rust-sdk/issues/187)) ([c34499a](https://github.com/inference-gateway/rust-sdk/commit/c34499a61cffbc5f9daa5503a43000817564ee80))
* sync generated types with schemas v1.2.2 ([#182](https://github.com/inference-gateway/rust-sdk/issues/182)) ([57a2de2](https://github.com/inference-gateway/rust-sdk/commit/57a2de24571613b8100f6440b97328107981d9fa))

## [0.29.0](https://github.com/inference-gateway/rust-sdk/compare/0.28.0...0.29.0) (2026-10-09)

### ✨ Features

* sync generated types with schemas v0.34.4 ([#171](https://github.com/inference-gateway/rust-sdk/issues/171)) ([df92f2a](https://github.com/inference-gateway/rust-sdk/commit/df92f2a9a93f4f35185817cde9b8485f76c6cb18))
* sync generated types with schemas v1.2.0 ([#178](https://github.com/inference-gateway/rust-sdk/issues/178)) ([7783abf](https://github.com/inference-gateway/rust-sdk/commit/7783abf41a8054f9787b257f2fe66c458ce165f5))

### 👷 CI

* **deps:** bump thiserror from 2.0.20 to 2.0.21 in the cargo group ([#173](https://github.com/inference-gateway/rust-sdk/issues/173)) ([f97dac3](https://github.com/inference-gateway/rust-sdk/commit/f97dac33bf3f2e6aa3363da9eeda9991eedb74a0))
* **deps:** bump tokio from 1.53.1 to 1.53.2 in the cargo group ([#181](https://github.com/inference-gateway/rust-sdk/issues/181)) ([9fe73f1](https://github.com/inference-gateway/rust-sdk/commit/9fe73f179ae79d5603b930124f0e9a7d50bf5baf))

### 📚 Documentation

* **agents:** add code readability guidelines ([#168](https://github.com/inference-gateway/rust-sdk/issues/168)) ([7e0b486](https://github.com/inference-gateway/rust-sdk/commit/7e0b4868574234c3a1cb605474aed0e474a19a6d))
* **agents:** add code readability guidelines ([#177](https://github.com/inference-gateway/rust-sdk/issues/177)) ([f16fc37](https://github.com/inference-gateway/rust-sdk/commit/f16fc37188387ccf763e84a55cfffb1f8e9937d7))
* note guardrail 403 from mcp_json_rpc ([#176](https://github.com/inference-gateway/rust-sdk/issues/176)) ([5bcf9cb](https://github.com/inference-gateway/rust-sdk/commit/5bcf9cb5b7a51d5de0ed430c53b5d0dcbb8bd3d7))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.280 -> 2.1.283 ([#169](https://github.com/inference-gateway/rust-sdk/issues/169)) ([099714c](https://github.com/inference-gateway/rust-sdk/commit/099714c2395621e46ceaab35999430697062a063))
* **deps:** bump claude-code 2.1.283 -> 2.1.285 ([#174](https://github.com/inference-gateway/rust-sdk/issues/174)) ([e2ba209](https://github.com/inference-gateway/rust-sdk/commit/e2ba2097f51b9981cef6774d8c432e4872a60f1d))
* **deps:** bump claude-code 2.1.285 -> 2.1.289 ([#179](https://github.com/inference-gateway/rust-sdk/issues/179)) ([33547f0](https://github.com/inference-gateway/rust-sdk/commit/33547f09d0fa3c7f5fdc5785a3478377711f4f6d))
* **deps:** bump infer CLI v0.208.0 -> v0.218.0 ([#170](https://github.com/inference-gateway/rust-sdk/issues/170)) ([0aa77e4](https://github.com/inference-gateway/rust-sdk/commit/0aa77e4f2772cd8b903f9db7e7fe51381360fc3b))
* **deps:** bump infer CLI v0.218.0 -> v0.221.1 ([#172](https://github.com/inference-gateway/rust-sdk/issues/172)) ([aff950f](https://github.com/inference-gateway/rust-sdk/commit/aff950f600eb262c6c725b3ff3783a3f43ad3617))
* **deps:** bump infer CLI v0.221.1 -> v0.226.0 ([#180](https://github.com/inference-gateway/rust-sdk/issues/180)) ([9a08a71](https://github.com/inference-gateway/rust-sdk/commit/9a08a71d85b9612afca6dd4edd42d4a5d24c1e84))

## [0.28.0](https://github.com/inference-gateway/rust-sdk/compare/0.27.2...0.28.0) (2026-09-26)

### ✨ Features

* expose temperature and request timeout on client ([#167](https://github.com/inference-gateway/rust-sdk/issues/167)) ([b17aab2](https://github.com/inference-gateway/rust-sdk/commit/b17aab29e60e0a7a15cbfcd0ea566215e6215e87))

## [0.27.2](https://github.com/inference-gateway/rust-sdk/compare/0.27.1...0.27.2) (2026-09-26)

### 📚 Documentation

* align provider lists with Provider enum ([#163](https://github.com/inference-gateway/rust-sdk/issues/163)) ([cf2205a](https://github.com/inference-gateway/rust-sdk/commit/cf2205ac61a451ab55cd1f686eab9daf56d10225))
* fix MCP env vars and stale run notes in examples ([#164](https://github.com/inference-gateway/rust-sdk/issues/164)) ([0841aa6](https://github.com/inference-gateway/rust-sdk/commit/0841aa6a2ff541c79243433450abfdd8a967bd1c))
* fix README snippets to compile on edition 2024 ([#165](https://github.com/inference-gateway/rust-sdk/issues/165)) ([8c592c7](https://github.com/inference-gateway/rust-sdk/commit/8c592c71d07876d2f3080d24105e7ffbd191a925))
* fix task analyse and add missing commit types ([#162](https://github.com/inference-gateway/rust-sdk/issues/162)) ([e15aaf8](https://github.com/inference-gateway/rust-sdk/commit/e15aaf8cf8e6f70a78a87e6d337bffffe32919d2))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.278 -> 2.1.280 ([#156](https://github.com/inference-gateway/rust-sdk/issues/156)) ([fdce11d](https://github.com/inference-gateway/rust-sdk/commit/fdce11dfb24cb93b3b47fc0b292d2b7428c8ebfe))
* **deps:** bump infer CLI v0.205.3 -> v0.208.0 ([#157](https://github.com/inference-gateway/rust-sdk/issues/157)) ([189b128](https://github.com/inference-gateway/rust-sdk/commit/189b128a2b33b2b1b52ab619f0bfeac67626decf))

## [0.27.1](https://github.com/inference-gateway/rust-sdk/compare/0.27.0...0.27.1) (2026-09-25)

### ♻️ Improvements

* sync types with schemas v0.34.2 and remove list_tools ([#155](https://github.com/inference-gateway/rust-sdk/issues/155)) ([33fa0a0](https://github.com/inference-gateway/rust-sdk/commit/33fa0a08bf4dbd71879b601836fea2a75778cb2e))

## [0.27.0](https://github.com/inference-gateway/rust-sdk/compare/0.26.1...0.27.0) (2026-09-25)

### ✨ Features

* sync types with schemas v0.34.0 and implement MCP endpoints ([#153](https://github.com/inference-gateway/rust-sdk/issues/153)) ([f613c0c](https://github.com/inference-gateway/rust-sdk/commit/f613c0c04dd9674513af4ef27d824c112d112550))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#152](https://github.com/inference-gateway/rust-sdk/issues/152)) ([0617cef](https://github.com/inference-gateway/rust-sdk/commit/0617cefd29f5cf7e962378f9a6571383f54d9895))
* **deps:** bump syn from 3.0.5 to 3.0.6 in the cargo group ([#154](https://github.com/inference-gateway/rust-sdk/issues/154)) ([b2930bf](https://github.com/inference-gateway/rust-sdk/commit/b2930bf423179f0e4066e4d5177ed1c289b9b540))

### 🔧 Miscellaneous

* **deps:** bump infer CLI v0.192.0 -> v0.205.3 ([#151](https://github.com/inference-gateway/rust-sdk/issues/151)) ([96de6d4](https://github.com/inference-gateway/rust-sdk/commit/96de6d4b534bc2b9a0dfb0951ca23ae944f2d658))

## [0.26.1](https://github.com/inference-gateway/rust-sdk/compare/0.26.0...0.26.1) (2026-09-23)

### ♻️ Improvements

* remove image variations and sync types with schemas v0.31.1 ([#150](https://github.com/inference-gateway/rust-sdk/issues/150)) ([d2ca34d](https://github.com/inference-gateway/rust-sdk/commit/d2ca34dcb14d6febc1dced469271a98c5e7a9292))

## [0.26.0](https://github.com/inference-gateway/rust-sdk/compare/0.25.1...0.26.0) (2026-09-23)

### ✨ Features

* sync schemas v0.31.0 and add create_sfx and create_music ([#145](https://github.com/inference-gateway/rust-sdk/issues/145)) ([2162a0b](https://github.com/inference-gateway/rust-sdk/commit/2162a0b374f78dbc3c2cb474fe287b1d711b19cc)), closes [#146](https://github.com/inference-gateway/rust-sdk/issues/146)

### 👷 CI

* **deps:** bump actions-rust-lang/setup-rust-toolchain ([#139](https://github.com/inference-gateway/rust-sdk/issues/139)) ([ef28726](https://github.com/inference-gateway/rust-sdk/commit/ef2872671984b003d85fce3bab5bf7628fd4c6ed))
* **deps:** bump syn from 3.0.4 to 3.0.5 in the cargo group ([#140](https://github.com/inference-gateway/rust-sdk/issues/140)) ([1e8d142](https://github.com/inference-gateway/rust-sdk/commit/1e8d142c4ca4d12809e133a15b032b0311691c54))
* **deps:** bump the cargo group with 2 updates ([#144](https://github.com/inference-gateway/rust-sdk/issues/144)) ([3c770d3](https://github.com/inference-gateway/rust-sdk/commit/3c770d3657677498035a2d7b18c79fe8db2407e5))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.245 -> 2.1.266 ([#142](https://github.com/inference-gateway/rust-sdk/issues/142)) ([b55dfbf](https://github.com/inference-gateway/rust-sdk/commit/b55dfbf7f5781e9825687586a226856be18939bd))
* **deps:** bump claude-code 2.1.266 -> 2.1.278 ([#149](https://github.com/inference-gateway/rust-sdk/issues/149)) ([8f0ea89](https://github.com/inference-gateway/rust-sdk/commit/8f0ea896ffb70004202be75442a74908c9c2599e))
* **deps:** bump infer CLI v0.183.0 -> v0.192.0 ([#143](https://github.com/inference-gateway/rust-sdk/issues/143)) ([d636ca7](https://github.com/inference-gateway/rust-sdk/commit/d636ca74653f5a65b5c27984b014f0b7b668073a))
* sync generated types with schemas v0.28.0 ([#141](https://github.com/inference-gateway/rust-sdk/issues/141)) ([66a73a7](https://github.com/inference-gateway/rust-sdk/commit/66a73a739953554cd0ef0d02fdfed0eea3209920))

## [0.25.1](https://github.com/inference-gateway/rust-sdk/compare/0.25.0...0.25.1) (2026-09-04)

### ♻️ Improvements

* change gateway env var ENABLE_IMAGES -> IMAGES_ENABLED ([#136](https://github.com/inference-gateway/rust-sdk/issues/136)) ([f455125](https://github.com/inference-gateway/rust-sdk/commit/f4551255b939e3aedfeaa0c3f4661c24cd4f7d22))

### 👷 CI

* **deps:** bump regress from 0.11.1 to 0.12.0 in the cargo group ([#137](https://github.com/inference-gateway/rust-sdk/issues/137)) ([e3cce7e](https://github.com/inference-gateway/rust-sdk/commit/e3cce7e47fe3aee4065fdc7f0ef652ed74615996))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.238 -> 2.1.245 ([#135](https://github.com/inference-gateway/rust-sdk/issues/135)) ([2fddde3](https://github.com/inference-gateway/rust-sdk/commit/2fddde3e7252b89c3b0e4785ed699220d953b3f1))
* sync generated types with schemas v0.27.4 ([#138](https://github.com/inference-gateway/rust-sdk/issues/138)) ([e4ed689](https://github.com/inference-gateway/rust-sdk/commit/e4ed689fc1152668710941fbfdcaf45a36e8c0d7))

## [0.25.0](https://github.com/inference-gateway/rust-sdk/compare/0.24.0...0.25.0) (2026-09-01)

### ✨ Features

* add language support to tts ([#134](https://github.com/inference-gateway/rust-sdk/issues/134)) ([0ddda81](https://github.com/inference-gateway/rust-sdk/commit/0ddda819edf63857fdabf06c5c8048dba5be1886))

## [0.24.0](https://github.com/inference-gateway/rust-sdk/compare/0.23.0...0.24.0) (2026-08-31)

### ✨ Features

* add Audio API client support (create_speech) ([#133](https://github.com/inference-gateway/rust-sdk/issues/133)) ([914f402](https://github.com/inference-gateway/rust-sdk/commit/914f40285fb493ef8670ab32b2ba9fcaa5df0b08))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#129](https://github.com/inference-gateway/rust-sdk/issues/129)) ([d7b33e8](https://github.com/inference-gateway/rust-sdk/commit/d7b33e8019fb4e3ebb3820c988a8ddfff571a354))
* **deps:** bump futures-util from 0.3.33 to 0.3.34 in the cargo group ([#127](https://github.com/inference-gateway/rust-sdk/issues/127)) ([8602a65](https://github.com/inference-gateway/rust-sdk/commit/8602a6583899b2a494019e5a57cb0233711d6037))
* **deps:** bump Swatinem/rust-cache in the github-actions group ([#125](https://github.com/inference-gateway/rust-sdk/issues/125)) ([b91499b](https://github.com/inference-gateway/rust-sdk/commit/b91499b1e2ac7ab696cda3a86bff25301b918890))
* **deps:** bump syn from 3.0.3 to 3.0.4 in the cargo group ([#131](https://github.com/inference-gateway/rust-sdk/issues/131)) ([4bf0760](https://github.com/inference-gateway/rust-sdk/commit/4bf07608b880974f019e27ffb8a81adccdaf64cc))
* **deps:** bump thiserror from 2.0.19 to 2.0.20 in the cargo group ([#126](https://github.com/inference-gateway/rust-sdk/issues/126)) ([41826a3](https://github.com/inference-gateway/rust-sdk/commit/41826a32b416a770811346ad9dbc5d86b88e6d47))

### 📚 Documentation

* Refresh AGENTS.md for coding agents ([#132](https://github.com/inference-gateway/rust-sdk/issues/132)) ([f11ede4](https://github.com/inference-gateway/rust-sdk/commit/f11ede4f940a02abf1e5d6185df13d33148963e5))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.201 -> 2.1.238 ([#128](https://github.com/inference-gateway/rust-sdk/issues/128)) ([2776d3a](https://github.com/inference-gateway/rust-sdk/commit/2776d3ae4ad1e7c8abcafd5eff73c19330aa4fe3))
* **deps:** bump infer CLI v0.155.0 -> v0.164.0 ([#124](https://github.com/inference-gateway/rust-sdk/issues/124)) ([6a0574b](https://github.com/inference-gateway/rust-sdk/commit/6a0574b1aed926b06c07a5efdd8d874bb8db60c1))
* **deps:** bump infer CLI v0.164.0 -> v0.183.0 ([#130](https://github.com/inference-gateway/rust-sdk/issues/130)) ([c36ad35](https://github.com/inference-gateway/rust-sdk/commit/c36ad35374b949ddf3155843e3f92d2b5c66eee6))

## [0.23.0](https://github.com/inference-gateway/rust-sdk/compare/0.22.1...0.23.0) (2026-08-05)

### ✨ Features

* sync generated types with schemas v0.22.0 ([#123](https://github.com/inference-gateway/rust-sdk/issues/123)) ([2a835f4](https://github.com/inference-gateway/rust-sdk/commit/2a835f48bdcfdf29d30aab4e091ee7ddaf461a93))

## [0.22.1](https://github.com/inference-gateway/rust-sdk/compare/0.22.0...0.22.1) (2026-08-04)

### 📚 Documentation

* **sdk:** document modalities include value in list_models_with_includes - schema v0.21.1 ([#122](https://github.com/inference-gateway/rust-sdk/issues/122)) ([f45ecac](https://github.com/inference-gateway/rust-sdk/commit/f45ecac7577843cce846cd331a66b0f89ce22129))

## [0.22.0](https://github.com/inference-gateway/rust-sdk/compare/0.21.0...0.22.0) (2026-08-01)

### ✨ Features

* add images edit and variations - schemas v0.19.1 ([#121](https://github.com/inference-gateway/rust-sdk/issues/121)) ([a3094ad](https://github.com/inference-gateway/rust-sdk/commit/a3094ad4dbd5c9f7897fb4cc5c04f0845a5b9bf2))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#120](https://github.com/inference-gateway/rust-sdk/issues/120)) ([1dd5428](https://github.com/inference-gateway/rust-sdk/commit/1dd54288add42a7ac78d0ad62b94413b5d68c130))

### 🔧 Miscellaneous

* sync generated types with schemas v0.18.1 ([#119](https://github.com/inference-gateway/rust-sdk/issues/119)) ([d22d52f](https://github.com/inference-gateway/rust-sdk/commit/d22d52f2689b1dee63808563fd7d283fd539f0b7))

## [0.21.0](https://github.com/inference-gateway/rust-sdk/compare/0.20.0...0.21.0) (2026-07-31)

### ✨ Features

* sync generated types with schemas v0.18.0 ([#118](https://github.com/inference-gateway/rust-sdk/issues/118)) ([c140e0a](https://github.com/inference-gateway/rust-sdk/commit/c140e0aaaf5694c753802b54660659e56e82fc12))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#117](https://github.com/inference-gateway/rust-sdk/issues/117)) ([24d4e6b](https://github.com/inference-gateway/rust-sdk/commit/24d4e6bfbf9153b313ed066aa3004da519c06d2d))

## [0.20.0](https://github.com/inference-gateway/rust-sdk/compare/0.19.0...0.20.0) (2026-07-31)

### ✨ Features

* sync generated types with schemas v0.17.0 ([#115](https://github.com/inference-gateway/rust-sdk/issues/115)) ([d83be52](https://github.com/inference-gateway/rust-sdk/commit/d83be526d94f55faa36ceab78f6932e23f500d1e))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#114](https://github.com/inference-gateway/rust-sdk/issues/114)) ([8088301](https://github.com/inference-gateway/rust-sdk/commit/80883010da8ddb57d09b626edb7ae9a96234bbee))

### 🔧 Miscellaneous

* **deps:** bump infer CLI v0.153.1 -> v0.155.0 ([#116](https://github.com/inference-gateway/rust-sdk/issues/116)) ([3b2eaa2](https://github.com/inference-gateway/rust-sdk/commit/3b2eaa222ec170283e8c354005fe6332d98ae25e))

## [0.19.0](https://github.com/inference-gateway/rust-sdk/compare/0.18.1...0.19.0) (2026-07-28)

### ✨ Features

* add output config for effort level with anthropics messages API ([#113](https://github.com/inference-gateway/rust-sdk/issues/113)) ([598f57a](https://github.com/inference-gateway/rust-sdk/commit/598f57a49f5b42fdbdb8ec5f378b1e2cb0cc86dc))

## [0.18.1](https://github.com/inference-gateway/rust-sdk/compare/0.18.0...0.18.1) (2026-07-28)

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#111](https://github.com/inference-gateway/rust-sdk/issues/111)) ([2e7c609](https://github.com/inference-gateway/rust-sdk/commit/2e7c609de630394cc7d7d3e00ebe80d9b72b369a))

### 🔧 Miscellaneous

* sync generated types with schemas v0.15.3 ([#112](https://github.com/inference-gateway/rust-sdk/issues/112)) ([3e744df](https://github.com/inference-gateway/rust-sdk/commit/3e744dff739545aaeb6cd215c872b7ec0f901faa))

## [0.18.0](https://github.com/inference-gateway/rust-sdk/compare/0.17.1...0.18.0) (2026-07-27)

### ✨ Features

* sync generated types with schemas v0.13.0 ([#109](https://github.com/inference-gateway/rust-sdk/issues/109)) ([432f248](https://github.com/inference-gateway/rust-sdk/commit/432f2484404d8c4f2e8e8e57b1dede7577335ea6))

### 🐛 Bug Fixes

* **ci:** update maintainer app ID to client ID in workflows and documentation ([697c51f](https://github.com/inference-gateway/rust-sdk/commit/697c51fe0ecbc1a75ac77983dde8ebd751ff1181))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#106](https://github.com/inference-gateway/rust-sdk/issues/106)) ([ed2d8a4](https://github.com/inference-gateway/rust-sdk/commit/ed2d8a4f226d73a04e9423916260507d58dab758))
* **deps:** bump quinn-proto from 0.11.14 to 0.11.16 ([#107](https://github.com/inference-gateway/rust-sdk/issues/107)) ([4c43527](https://github.com/inference-gateway/rust-sdk/commit/4c43527f0839d120278cf242c3006334e0f982f7))

### 🔧 Miscellaneous

* **deps:** bump infer CLI v0.147.1 -> v0.153.1 ([#108](https://github.com/inference-gateway/rust-sdk/issues/108)) ([203ddbe](https://github.com/inference-gateway/rust-sdk/commit/203ddbe84535723a2769c3dbe185d38ea5ea642f))
* sync generated types with schemas v0.14.0 ([#110](https://github.com/inference-gateway/rust-sdk/issues/110)) ([2338aae](https://github.com/inference-gateway/rust-sdk/commit/2338aae0ae2d4bc1f390bc2958dc12e263fb7e2d))

## [0.17.1](https://github.com/inference-gateway/rust-sdk/compare/0.17.0...0.17.1) (2026-07-23)

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#103](https://github.com/inference-gateway/rust-sdk/issues/103)) ([4bb325a](https://github.com/inference-gateway/rust-sdk/commit/4bb325a2233a2a633c7eb048d3d01d65a0b66255))
* **deps:** bump actions/checkout in the github-actions group ([#104](https://github.com/inference-gateway/rust-sdk/issues/104)) ([219f78b](https://github.com/inference-gateway/rust-sdk/commit/219f78b24e0a6c22eaa43e96adc6b640cbba99d2))
* **deps:** bump the cargo group with 8 updates ([#105](https://github.com/inference-gateway/rust-sdk/issues/105)) ([4f2aa30](https://github.com/inference-gateway/rust-sdk/commit/4f2aa30fc68be23835640dac09d0f7f094fda7aa))

## [0.17.0](https://github.com/inference-gateway/rust-sdk/compare/0.16.0...0.17.0) (2026-07-21)

### ✨ Features

* sync generated types with schemas v0.11.1 ([#102](https://github.com/inference-gateway/rust-sdk/issues/102)) ([4e21dcd](https://github.com/inference-gateway/rust-sdk/commit/4e21dcd90ea8ae0c07c6b4884b7585dc802204b3))

## [0.16.0](https://github.com/inference-gateway/rust-sdk/compare/0.15.0...0.16.0) (2026-07-21)

### ✨ Features

* sync generated types with schemas v0.10.0 ([#101](https://github.com/inference-gateway/rust-sdk/issues/101)) ([a9cb185](https://github.com/inference-gateway/rust-sdk/commit/a9cb18544ed11aae5cf9989f2198e2987b676e12))
* sync Model types with /v1/models include parameter ([#99](https://github.com/inference-gateway/rust-sdk/issues/99)) ([63d2fa5](https://github.com/inference-gateway/rust-sdk/commit/63d2fa57f9167b37fe33ad7c47092718c0bb1fe7))

### 👷 CI

* add deterministic schemas type sync ([#100](https://github.com/inference-gateway/rust-sdk/issues/100)) ([aaa56f9](https://github.com/inference-gateway/rust-sdk/commit/aaa56f98763e6cf37403216e6a0bd9b54933faf3))

## [0.15.0](https://github.com/inference-gateway/rust-sdk/compare/0.14.1...0.15.0) (2026-07-18)

### ✨ Features

* add llamacpp provider support ([#95](https://github.com/inference-gateway/rust-sdk/issues/95)) ([29a46ea](https://github.com/inference-gateway/rust-sdk/commit/29a46eace6670969719c95cd55ca8cedc4d52f3d))

### 👷 CI

* **claude:** centralize claude.yml via reusable workflow ([#89](https://github.com/inference-gateway/rust-sdk/issues/89)) ([d2a8ee4](https://github.com/inference-gateway/rust-sdk/commit/d2a8ee4785ae179b14fe1abe554c77ddfcdd0c8f))
* **deps:** bump actions/setup-node in the github-actions group ([#92](https://github.com/inference-gateway/rust-sdk/issues/92)) ([63698db](https://github.com/inference-gateway/rust-sdk/commit/63698db3a6d81a96339c62cb80d89d96c312e759))
* **deps:** bump the cargo group with 2 updates ([#93](https://github.com/inference-gateway/rust-sdk/issues/93)) ([3357dec](https://github.com/inference-gateway/rust-sdk/commit/3357dec6c06c027786a30394e2beadbc2f1f613f))
* **infer:** centralize infer.yml via reusable workflow ([#86](https://github.com/inference-gateway/rust-sdk/issues/86)) ([e0e70c3](https://github.com/inference-gateway/rust-sdk/commit/e0e70c3413dd122b37ab0ee82289ff54522f8bbd))
* **infer:** centralize infer.yml via reusable workflow ([#87](https://github.com/inference-gateway/rust-sdk/issues/87)) ([89b7929](https://github.com/inference-gateway/rust-sdk/commit/89b792968ee01ae93db56e8f373413c8365a5356))
* **release:** update semantic release and plugins to latest versions with local installation ([cf3f0b3](https://github.com/inference-gateway/rust-sdk/commit/cf3f0b35254cd87a9d3745925ec9fda308e17a43))
* restrict default workflow token permissions to contents: read ([#85](https://github.com/inference-gateway/rust-sdk/issues/85)) ([8332324](https://github.com/inference-gateway/rust-sdk/commit/833232495b6c0e6fb30631d68b384a710d6e2705))

### 🔧 Miscellaneous

* **deps:** bump claude-code 2.1.197 -> 2.1.201 ([#80](https://github.com/inference-gateway/rust-sdk/issues/80)) ([5ab3e90](https://github.com/inference-gateway/rust-sdk/commit/5ab3e90f42f99da29beb9556bcdfefecad3d5dde))
* **deps:** bump claude-code-action v1.0.165 -> v1.0.169 ([#88](https://github.com/inference-gateway/rust-sdk/issues/88)) ([1bd571f](https://github.com/inference-gateway/rust-sdk/commit/1bd571f9e3b756e8b8ea40cda03469e5ccadd9f1))
* **deps:** bump infer CLI v0.130.1 -> v0.133.0, infer-action v0.23.1 -> v0.26.0 ([#81](https://github.com/inference-gateway/rust-sdk/issues/81)) ([66d0524](https://github.com/inference-gateway/rust-sdk/commit/66d052427156699d61bc3bc7bbf88f4006ce82e2))
* **deps:** bump infer CLI v0.133.0 -> v0.133.1, infer-action v0.26.0 -> v0.27.1 ([#82](https://github.com/inference-gateway/rust-sdk/issues/82)) ([df3c7f9](https://github.com/inference-gateway/rust-sdk/commit/df3c7f979643116418121bf190824c543029a31f))
* **deps:** bump infer CLI v0.133.1 -> v0.137.0, infer-action v0.27.1 -> v0.29.0 ([#83](https://github.com/inference-gateway/rust-sdk/issues/83)) ([206bbae](https://github.com/inference-gateway/rust-sdk/commit/206bbaec99c4aaf6164efe00ce8e792e711c7ba8))
* **deps:** bump infer CLI v0.137.0 -> v0.138.0, infer-action v0.29.0 -> v0.30.1 ([#84](https://github.com/inference-gateway/rust-sdk/issues/84)) ([1941802](https://github.com/inference-gateway/rust-sdk/commit/1941802641f336120f3902c8e632e6c35b413d9a))
* **deps:** bump infer CLI v0.138.0 -> v0.141.0 ([#90](https://github.com/inference-gateway/rust-sdk/issues/90)) ([10ea2b6](https://github.com/inference-gateway/rust-sdk/commit/10ea2b6f8fd0ebd4850c727b99876894ea1fae9b))
* **deps:** bump infer CLI v0.141.0 -> v0.147.1 ([#91](https://github.com/inference-gateway/rust-sdk/issues/91)) ([dd372a3](https://github.com/inference-gateway/rust-sdk/commit/dd372a36f832ec4f5b69f6a3293181d34a3d85b2))
* **release:** update GitHub App credentials to use RELEASER_APP_ID and RELEASER_APP_PRIVATE_KEY ([95bd056](https://github.com/inference-gateway/rust-sdk/commit/95bd0561d68e08f8d2949724f0a3cd220a72b07d))

## [0.14.1](https://github.com/inference-gateway/rust-sdk/compare/0.14.0...0.14.1) (2026-07-05)

## [0.14.0](https://github.com/inference-gateway/rust-sdk/compare/0.13.4...0.14.0) (2026-07-05)

## [0.13.4](https://github.com/inference-gateway/rust-sdk/compare/0.13.3...0.13.4) (2026-05-20)

### 👷 CI

* **dependabot:** Add dependabot to help with dependecies upgrades ([51c3478](https://github.com/inference-gateway/rust-sdk/commit/51c3478d42d7588e0e0b5481a70c01e5a819034b))
* **deps:** Bump anthropics/claude-code-action in the github-actions group ([#24](https://github.com/inference-gateway/rust-sdk/issues/24)) ([e01e3b3](https://github.com/inference-gateway/rust-sdk/commit/e01e3b355aad1d683003da513e59c50dbce3eb26))
* **deps:** Bump the cargo group with 2 updates ([#23](https://github.com/inference-gateway/rust-sdk/issues/23)) ([9574356](https://github.com/inference-gateway/rust-sdk/commit/9574356fc1d517c910e8edcb849b53c4d9bc08eb))
* **deps:** Bump the github-actions group with 2 updates ([#20](https://github.com/inference-gateway/rust-sdk/issues/20)) ([2db874b](https://github.com/inference-gateway/rust-sdk/commit/2db874b5484ae1603bfb278aceee8b1079bec89f))
* Enable display report for Claude Code action ([b5c1a40](https://github.com/inference-gateway/rust-sdk/commit/b5c1a40e25ca2847fa02a6b89cabc64e4b34516d))
* Update task installation method in Claude workflow ([72b6ddd](https://github.com/inference-gateway/rust-sdk/commit/72b6dddc8d38c659e95b4459ac26e0ba4931d92c))

### 🔧 Miscellaneous

* Add flox manifest.lock file ([19bd012](https://github.com/inference-gateway/rust-sdk/commit/19bd012832ab9a5f0c46f38bf86e3bb26544c81e))
* **deps:** Bump claude-code version to latest and add infer CLI to flox environment ([63326b8](https://github.com/inference-gateway/rust-sdk/commit/63326b8fdc78c467e07f44e86c87fba25f596c32))
* Remove outdated issue templates for bug reports, feature requests, and refactor requests ([65ee4e6](https://github.com/inference-gateway/rust-sdk/commit/65ee4e6e27e6b2f07546427265f17215450e5f5b))

### 📦 Miscellaneous

* **deps): Revert "build(deps:** Bump the cargo group with 2 updates ([#21](https://github.com/inference-gateway/rust-sdk/issues/21))" ([#22](https://github.com/inference-gateway/rust-sdk/issues/22)) ([2f69a6f](https://github.com/inference-gateway/rust-sdk/commit/2f69a6fdc4e3203924c903f68d5d8bee9be17141))
* **deps:** Bump the cargo group with 2 updates ([#21](https://github.com/inference-gateway/rust-sdk/issues/21)) ([be95962](https://github.com/inference-gateway/rust-sdk/commit/be95962f5d75535c3fe7e06880b5d5c7d7139883))

## [0.13.3](https://github.com/inference-gateway/rust-sdk/compare/0.13.2...0.13.3) (2026-05-07)

### 👷 CI

* **claude:** Update claude-code-action version and refine system prompt instructions ([16cc917](https://github.com/inference-gateway/rust-sdk/commit/16cc917469c03406452bb60a622045c98e7f0d64))

## [0.13.2](https://github.com/inference-gateway/rust-sdk/compare/0.13.1...0.13.2) (2026-05-06)

### 👷 CI

* Add explicit rust-toolchain so the actions know what to run ([6eba510](https://github.com/inference-gateway/rust-sdk/commit/6eba5104e946cafa000765da8d5552fdf4cab79a))

## [0.13.1](https://github.com/inference-gateway/rust-sdk/compare/0.13.0...0.13.1) (2026-05-06)

### 👷 CI

* **release:** Drop unused conventional-changelog-cli dependency ([34053b3](https://github.com/inference-gateway/rust-sdk/commit/34053b3846be747f5810ef720860e79c603f6949))
* **release:** Switch crates.io publish to OIDC trusted publishing ([403d524](https://github.com/inference-gateway/rust-sdk/commit/403d5240ab4bb561b8170d93b775d9ba51c50245))

### 📚 Documentation

* **claude:** Refresh CLAUDE.md for current architecture ([d541364](https://github.com/inference-gateway/rust-sdk/commit/d5413648edeb594f709a942ee21663909aa24b2e))

## [0.13.0](https://github.com/inference-gateway/rust-sdk/compare/0.12.0...0.13.0) (2026-05-06)

### ✨ Features

* **examples:** Add list and chat example crates ([a608f4b](https://github.com/inference-gateway/rust-sdk/commit/a608f4b0a2d0af1f86cedef7ddc78015622f922c))

### ♻️ Improvements

* Generate the types and use them in the client ([64c598a](https://github.com/inference-gateway/rust-sdk/commit/64c598a72dbf7a22519b6dbccd404cf2e0b3528f))
* Rename all instances of deepseek-chat to deepseek-v4-flash ([e6aca0e](https://github.com/inference-gateway/rust-sdk/commit/e6aca0e9d688076366dea19f7bfd596782b7d21f))

### 🐛 Bug Fixes

* **client:** Route health_check past versioned base URL ([6b93421](https://github.com/inference-gateway/rust-sdk/commit/6b9342137d6f226079b845736040ad0ceba58302))

### 📚 Documentation

* **readme:** Add centered title, badges, and Examples link ([ba4db93](https://github.com/inference-gateway/rust-sdk/commit/ba4db934417913b392bf3b3dece3979ffd114810))
* Update AGENTS.md with comprehensive guidance ([9db7b62](https://github.com/inference-gateway/rust-sdk/commit/9db7b6250ddac07399f7ebca0182d3dc0fb088b7))

### 🔧 Miscellaneous

* **deps:** Bump all versions to latest ([169bda0](https://github.com/inference-gateway/rust-sdk/commit/169bda006db593aec85e88778438a155d6deabdf))
* **env:** Add MOONSHOT_API_KEY to .env.example ([a424ea3](https://github.com/inference-gateway/rust-sdk/commit/a424ea3981a0875dc22a0fe7c6cc4b8831bcf24a))
* **infer:** Regenerate configs ([0e8b88d](https://github.com/inference-gateway/rust-sdk/commit/0e8b88df450f84ad11342dd12542a9a783de3596))
* **infer:** Sync openapi.yaml and drop ChatCompletionChoice patch ([c73906b](https://github.com/inference-gateway/rust-sdk/commit/c73906b62b553289a67e8bdd5314343ea6d7bc67)), closes [inference-gateway/schemas#28](https://github.com/inference-gateway/schemas/issues/28)

## [0.12.0](https://github.com/inference-gateway/rust-sdk/compare/0.11.0...0.12.0) (2025-11-21)

### ✨ Features

* Sync SDK with latest OpenAPI specification ([#15](https://github.com/inference-gateway/rust-sdk/issues/15)) ([b655389](https://github.com/inference-gateway/rust-sdk/commit/b655389278e8b29f9b7ef3bb984aec57e2e5a823))
* Update default models and docs for flox ([5a3f97b](https://github.com/inference-gateway/rust-sdk/commit/5a3f97b09a306121a0a96f154767647bab40ccfa))

### 🐛 Bug Fixes

* resolve markdownlint violations in AGENTS.md ([8240142](https://github.com/inference-gateway/rust-sdk/commit/82401426352204cc2fe27ddd6f68b7c7eb3da33b))

### 🔧 Miscellaneous

* Add .env.example ([1099147](https://github.com/inference-gateway/rust-sdk/commit/109914732f9e548ec1875ba61b18dd6814564a01))
* Add infer CLI ([c9dfc98](https://github.com/inference-gateway/rust-sdk/commit/c9dfc98462e063ba139459b539a3f92af490a535))
* Add issue templates ([9626778](https://github.com/inference-gateway/rust-sdk/commit/96267788ce7f658405e90b5e80798777d16bb324))
* Add markdownlint ([398e3b6](https://github.com/inference-gateway/rust-sdk/commit/398e3b6f89e4d4b2e5c4d6082c2432c9175784d9))
* Claude PR Assistant workflow ([#13](https://github.com/inference-gateway/rust-sdk/issues/13)) ([a52795d](https://github.com/inference-gateway/rust-sdk/commit/a52795d8f1cd347cf3cff9a1dd8c74bd102a9a81))

### 📦 Miscellaneous

* Add flox environment ([bba25a4](https://github.com/inference-gateway/rust-sdk/commit/bba25a41f3540e12f42213e21ae9cea04db7595a))

## [0.11.0](https://github.com/inference-gateway/rust-sdk/compare/0.10.0...0.11.0) (2025-07-26)

### ✨ Features

* Implement Google Provider ([#11](https://github.com/inference-gateway/rust-sdk/issues/11)) ([0df4342](https://github.com/inference-gateway/rust-sdk/commit/0df4342e7c9ea346bf9d4df4c8df83c640431b82))

### 🔧 Miscellaneous

* Update dependencies to latest versions ([#12](https://github.com/inference-gateway/rust-sdk/issues/12)) ([64fdd1e](https://github.com/inference-gateway/rust-sdk/commit/64fdd1eb1c5124f174ce35d87e6d453c6744c952))

## [0.10.0](https://github.com/inference-gateway/rust-sdk/compare/0.9.2...0.10.0) (2025-05-26)

### ✨ Features

* Implement MCP List Tools ([#9](https://github.com/inference-gateway/rust-sdk/issues/9)) ([1f07d95](https://github.com/inference-gateway/rust-sdk/commit/1f07d95c9241fd77cbbd9c6490333d01c3acf582))

## [0.9.2](https://github.com/inference-gateway/rust-sdk/compare/0.9.1...0.9.2) (2025-03-21)

### 📚 Documentation

* **fix:** Update InferenceGatewayClient URL to include version path ([8dadd0f](https://github.com/inference-gateway/rust-sdk/commit/8dadd0f5be92168fc2dcf3ef8d0f04b9893a4611))

## [0.9.1](https://github.com/inference-gateway/rust-sdk/compare/0.9.0...0.9.1) (2025-03-21)

### ♻️ Improvements

* Make rust-sdk OpenAI Compatible ([#8](https://github.com/inference-gateway/rust-sdk/issues/8)) ([08f92dc](https://github.com/inference-gateway/rust-sdk/commit/08f92dc5d77deaf57c6e4b6fcc29aa4ca73aa954))

## [0.9.1-rc.5](https://github.com/inference-gateway/rust-sdk/compare/0.9.1-rc.4...0.9.1-rc.5) (2025-03-21)

### ♻️ Improvements

* Improve example for Tool-Use ([bc647da](https://github.com/inference-gateway/rust-sdk/commit/bc647dad7686aecd63a9fa38617dfe3a29d3bdb0))

## [0.9.1-rc.4](https://github.com/inference-gateway/rust-sdk/compare/0.9.1-rc.3...0.9.1-rc.4) (2025-03-21)

### ♻️ Improvements

* Remove ToolFunctionResponse and update ToolCallResponse to use ChatCompletionMessageToolCallFunction ([e3d29bb](https://github.com/inference-gateway/rust-sdk/commit/e3d29bbd291d84708f4f37e0cdc338829b4cface))

### 📚 Documentation

* Enhance README with updated response types and improved logging ([651720b](https://github.com/inference-gateway/rust-sdk/commit/651720ba50cec350c92bce4f72a353c3d9189d9b))

## [0.9.1-rc.3](https://github.com/inference-gateway/rust-sdk/compare/0.9.1-rc.2...0.9.1-rc.3) (2025-03-21)

### ♻️ Improvements

* Update API endpoints and logging for model listing ([96fec11](https://github.com/inference-gateway/rust-sdk/commit/96fec11450919679eafca4b46a436713831ccca9))

## [0.9.1-rc.2](https://github.com/inference-gateway/rust-sdk/compare/0.9.1-rc.1...0.9.1-rc.2) (2025-03-21)

### ♻️ Improvements

* Update model response structures for clarity and consistency ([5ca2eb5](https://github.com/inference-gateway/rust-sdk/commit/5ca2eb5baad76b4ad3aaf405233036cd2e0b539c))

### 🔧 Miscellaneous

* Update dependencies for improved performance and security ([6079995](https://github.com/inference-gateway/rust-sdk/commit/607999577166554c32264327e20da2daa0b8b94e))

## [0.9.1-rc.1](https://github.com/inference-gateway/rust-sdk/compare/0.9.0...0.9.1-rc.1) (2025-03-20)

### ♻️ Improvements

* Add streaming response structures for chat completion ([0dd7b56](https://github.com/inference-gateway/rust-sdk/commit/0dd7b5693f14d086acdacc7356b34caf73eb7035))
* Download the OpenAPI spec ([7701059](https://github.com/inference-gateway/rust-sdk/commit/7701059e64ae6073e73803b1ddb4fbc93dc35417))
* Remove Google provider from the Provider enum ([5a98051](https://github.com/inference-gateway/rust-sdk/commit/5a98051437c3cc6578b7de86ef937ae4736b7184))
* Remove nullable fields from OpenAPI schema definitions ([461750f](https://github.com/inference-gateway/rust-sdk/commit/461750facb43b70a3112f867cb689711804ca560))
* Rename default client method to new_default for clarity ([8735999](https://github.com/inference-gateway/rust-sdk/commit/87359996264e6d50a3ef078080794d3254ed9e06))
* Rename GenerateRequest to CreateChatCompletionRequest and remove ssevents field ([52c4008](https://github.com/inference-gateway/rust-sdk/commit/52c40089ec6c59fce0c9748f8f1c985cd81e6fab))
* Restructure response to be compatible with OpenAI ([88da800](https://github.com/inference-gateway/rust-sdk/commit/88da80062a23a272be04c54b2d81a667004ca066))
* Start by implementing default and base_url ([1afdaac](https://github.com/inference-gateway/rust-sdk/commit/1afdaac83a7cccd8405db1eeddb387dc0822260e))
* Update JSON response format to include new fields for chat completion ([38869a1](https://github.com/inference-gateway/rust-sdk/commit/38869a19293385f5c6660adb5c3b79afddf2b906))
* Update JSON response structure with new fields for chat completion ([340c02c](https://github.com/inference-gateway/rust-sdk/commit/340c02c006aa397b0ce8e7b512b9bf9c6e244f8a))
* Update tool call structures for chat completion and enhance argument parsing ([c867978](https://github.com/inference-gateway/rust-sdk/commit/c86797846676a266f477d906f1e9a9a2e12f41cd))

### 🐛 Bug Fixes

* Add output logging for version determination error in release workflow ([d49ba50](https://github.com/inference-gateway/rust-sdk/commit/d49ba50bd4111b28b722ae78657c6660909c0932))

## [0.9.0](https://github.com/inference-gateway/rust-sdk/compare/0.8.0...0.9.0) (2025-02-11)

### ✨ Features

* Add max_tokens option to generate_content ([#5](https://github.com/inference-gateway/rust-sdk/issues/5)) ([fc21cf2](https://github.com/inference-gateway/rust-sdk/commit/fc21cf234e694c8d27dd54bfdb169157cce21288))

## [0.8.0](https://github.com/inference-gateway/rust-sdk/compare/0.7.0...0.8.0) (2025-02-10)

### ✨ Features

* Tool-Use functions call ([#4](https://github.com/inference-gateway/rust-sdk/issues/4)) ([efd8e6b](https://github.com/inference-gateway/rust-sdk/commit/efd8e6b9c4d9bf99f776e3f26a8a627713757482)), closes [#3](https://github.com/inference-gateway/rust-sdk/issues/3)

### ♻️ Improvements

* Remove tool_calls from Message struct and update related tests ([265bdec](https://github.com/inference-gateway/rust-sdk/commit/265bdec49b9a4394cb78e0bf286f0c267a9a3b06))

### 👷 CI

* Improve the Release Process Allowing to have Release Candidates ([#3](https://github.com/inference-gateway/rust-sdk/issues/3)) ([b97e5da](https://github.com/inference-gateway/rust-sdk/commit/b97e5da228ccfa8719f0211a0a28fa344bf4954c))

### 📚 Documentation

* Remove unnecessary code block from README.md ([dcb7c26](https://github.com/inference-gateway/rust-sdk/commit/dcb7c26493be82790615b7434acbf3ddb13b4fc1))

## [0.8.0-rc.2](https://github.com/inference-gateway/rust-sdk/compare/0.8.0-rc.1...0.8.0-rc.2) (2025-02-10)

### ♻️ Improvements

* Implement Default trait for Message and MessageRole structs ([cb43ca8](https://github.com/inference-gateway/rust-sdk/commit/cb43ca8034cec51bb4037e21dd1be9a8ce7312f3))
* Initialize the client with tools optionally ([9c56170](https://github.com/inference-gateway/rust-sdk/commit/9c56170a17939b7ecf8a71ae04425313cf97727c))
* Use in the tests two different conventions to see what's possible ([eef16e8](https://github.com/inference-gateway/rust-sdk/commit/eef16e8afedd2b28a2a54aa25f2364adfe11973b))

### 📚 Documentation

* Enhance InferenceGatewayAPI docblocks with additional error handling and return details ([b666c33](https://github.com/inference-gateway/rust-sdk/commit/b666c3338d81e193396d43d927a5b09569f70752))
* Improve the docs for Tool-Use, update it ([9e5f5da](https://github.com/inference-gateway/rust-sdk/commit/9e5f5da14120b553ef045502dd704be5dcccd67f))
* Improve the example by mentioning the workflow of messages exchange ([ef474b4](https://github.com/inference-gateway/rust-sdk/commit/ef474b427fd28527b589d7ff966acda4ea1d3cec))
* Remove redundant whitespace in InferenceGatewayAPI documentation ([422e857](https://github.com/inference-gateway/rust-sdk/commit/422e8571c862547bf78aa2415528bf0814084319))
* Resort functions examples, healthcheck is less important so put it at the bottom ([e6eb55d](https://github.com/inference-gateway/rust-sdk/commit/e6eb55d89a32a39603496303ed2b4d05b8bbf885))
* Update the example in the README.md ([0fda0dc](https://github.com/inference-gateway/rust-sdk/commit/0fda0dc4dbed741dbfe8b62197ed6aea43e6b9e5))

### ✅ Miscellaneous

* Add assertion for tool_calls length in response test ([4edcd4b](https://github.com/inference-gateway/rust-sdk/commit/4edcd4b43e64bca6a1ac1856e8e57c4eabd0e0a8))

## [0.8.0-rc.1](https://github.com/inference-gateway/rust-sdk/compare/0.7.1-rc.3...0.8.0-rc.1) (2025-02-09)

### ✨ Features

* Add optional tool_call_id to Message struct and update serialization tests ([d51e911](https://github.com/inference-gateway/rust-sdk/commit/d51e9115bbcd4fb5f098e99dfda9f11c00febf07))

## [0.7.1-rc.3](https://github.com/inference-gateway/rust-sdk/compare/0.7.1-rc.2...0.7.1-rc.3) (2025-02-09)

### ♻️ Improvements

* Remove ToolParameterType and ToolParameter structs to simplify code ([0e4d1b4](https://github.com/inference-gateway/rust-sdk/commit/0e4d1b4a0519adb1c23dc5f25f841af72e7c6527))
* Rename parameters to arguments in ToolFunctionResponse and update ToolCallResponse structure ([3f36c5f](https://github.com/inference-gateway/rust-sdk/commit/3f36c5f969a7b46417613c9fd11f1760d841ff76))

## [0.7.1-rc.2](https://github.com/inference-gateway/rust-sdk/compare/0.7.1-rc.1...0.7.1-rc.2) (2025-02-09)

### 🐛 Bug Fixes

* Enhance Tool and ToolFunction structures with description and parameters updates, use JSON raw value for now ([cdf6eca](https://github.com/inference-gateway/rust-sdk/commit/cdf6eca712c07003841cea55d57ae62cfa3bca2b))

## [0.7.1-rc.1](https://github.com/inference-gateway/rust-sdk/compare/0.7.0...0.7.1-rc.1) (2025-02-08)

### ♻️ Improvements

* Remove tool_calls from Message struct and update related tests ([265bdec](https://github.com/inference-gateway/rust-sdk/commit/265bdec49b9a4394cb78e0bf286f0c267a9a3b06))

### 👷 CI

* Improve the Release Process Allowing to have Release Candidates ([#3](https://github.com/inference-gateway/rust-sdk/issues/3)) ([b97e5da](https://github.com/inference-gateway/rust-sdk/commit/b97e5da228ccfa8719f0211a0a28fa344bf4954c))

### 📚 Documentation

* Remove unnecessary code block from README.md ([dcb7c26](https://github.com/inference-gateway/rust-sdk/commit/dcb7c26493be82790615b7434acbf3ddb13b4fc1))

## [0.7.0](https://github.com/inference-gateway/rust-sdk/compare/0.6.3...0.7.0) (2025-02-07)

### ✨ Features

* Add tool call functionality to Message struct and related types ([dba7f19](https://github.com/inference-gateway/rust-sdk/commit/dba7f196fb048c55c8e6fdeb0fee22a99a8c9ec0))
* Implement Tool-Use ([#2](https://github.com/inference-gateway/rust-sdk/issues/2)) ([1a484a7](https://github.com/inference-gateway/rust-sdk/commit/1a484a724748a371db4cffa8d94f2668b1d5b96b))

### 📚 Documentation

* **openapi:** Add Tool schema and update Message structure in OpenAPI definition ([ae377e9](https://github.com/inference-gateway/rust-sdk/commit/ae377e9d43ae117852b487533762b5449b5bf2ca))

## [0.6.3](https://github.com/inference-gateway/rust-sdk/compare/0.6.2...0.6.3) (2025-02-04)

### 🔧 Miscellaneous

* Add Clone trait to Message struct for improved usability ([e5ebd50](https://github.com/inference-gateway/rust-sdk/commit/e5ebd50874138a8a5a7cc30a154929bca4244929))

## [0.6.2](https://github.com/inference-gateway/rust-sdk/compare/0.6.1...0.6.2) (2025-02-02)

### 📚 Documentation

* Update README to include serde dependencies for stream response content deserialization ([b9d2fa7](https://github.com/inference-gateway/rust-sdk/commit/b9d2fa7e28e089d57b83a6f7baf7aae8087bf224))

## [0.6.1](https://github.com/inference-gateway/rust-sdk/compare/0.6.0...0.6.1) (2025-02-02)

### 📚 Documentation

* Add Streaming Content section to README with usage examples ([4e135a4](https://github.com/inference-gateway/rust-sdk/commit/4e135a43d779d30424148bf4c4b80c65b7af7fdf))

## [0.6.0](https://github.com/inference-gateway/rust-sdk/compare/0.5.8...0.6.0) (2025-02-02)

### ✨ Features

* Add streaming support for content generation and enhance error handling ([5c574c3](https://github.com/inference-gateway/rust-sdk/commit/5c574c313a6839d538bc65de28fb5264f3e9e006))
* Implement streaming API so the client can receive Server Sent Events ([32060e0](https://github.com/inference-gateway/rust-sdk/commit/32060e0c30c68211a9cea5c3c34f53f382ec15f5))

### ♻️ Improvements

* Refactor content generation stream to use SSEvents struct for improved event handling ([1411d15](https://github.com/inference-gateway/rust-sdk/commit/1411d15fce253aaed53fffa97f145e947c1f435c))

### 🔧 Miscellaneous

* Add TODO to enhance the error handling of streaming with retries ([4162ad7](https://github.com/inference-gateway/rust-sdk/commit/4162ad7aada9ed86295b330c9af7fdb3b8d2d8a6))
* Remove unnecessary blank line in content generation stream ([b4698b8](https://github.com/inference-gateway/rust-sdk/commit/b4698b8930b9d1570e2565e562027b0b431f5dbb))
* Update openapi - removed google AI Studio and Implemented Streaming ([924e23e](https://github.com/inference-gateway/rust-sdk/commit/924e23eb6214f417549db30822aca40f56ba68d8))

## [0.5.8](https://github.com/inference-gateway/rust-sdk/compare/0.5.7...0.5.8) (2025-01-29)

### 📚 Documentation

* Update health check method to use async/await for improved API responsiveness ([0e5d245](https://github.com/inference-gateway/rust-sdk/commit/0e5d2453d5cc8ff06f9e2940902948334b2acde1))
* Update README with client usage examples and enhance API interaction details ([4d86541](https://github.com/inference-gateway/rust-sdk/commit/4d865419c9576173ff30c9b77123fe2976e80abd))

## [0.5.7](https://github.com/inference-gateway/rust-sdk/compare/0.5.6...0.5.7) (2025-01-29)

### 🔧 Miscellaneous

* Add case-insensitive provider aliases and update URL generation ([0715d11](https://github.com/inference-gateway/rust-sdk/commit/0715d113a2a5ffbf243f8bb2fae331a8c115228a))

## [0.5.6](https://github.com/inference-gateway/rust-sdk/compare/0.5.5...0.5.6) (2025-01-29)

### ✅ Miscellaneous

* Remove unnecessary lowercase conversion for provider string and enhance error handling in API responses ([cdeb27c](https://github.com/inference-gateway/rust-sdk/commit/cdeb27caebe9fda6c5b3165492eae939be23a581))

## [0.5.5](https://github.com/inference-gateway/rust-sdk/compare/0.5.4...0.5.5) (2025-01-29)

### 🐛 Bug Fixes

* Ensure provider string is lowercase in URL generation for consistency ([f84314c](https://github.com/inference-gateway/rust-sdk/commit/f84314c76286ddfa46b01b269f07b039a17c064d))

## [0.5.4](https://github.com/inference-gateway/rust-sdk/compare/0.5.3...0.5.4) (2025-01-29)

### 📚 Documentation

* Update main function to return GatewayError instead of Box<dyn Error> ([9c8bbc3](https://github.com/inference-gateway/rust-sdk/commit/9c8bbc3d7b341184568aea5f06fe22ee1cf441a2))

### 🔧 Miscellaneous

* Implement TryFrom for Provider just in case users want to convert the string to an enum ([3da7e50](https://github.com/inference-gateway/rust-sdk/commit/3da7e50619fbd8dc0ae803b52ec935d07251cacd))
* Update dependencies and refactor main function for async support ([b99d520](https://github.com/inference-gateway/rust-sdk/commit/b99d5205a8457cc99b37f4a8adf20e46604d3b53))

## [0.5.3](https://github.com/inference-gateway/rust-sdk/compare/0.5.2...0.5.3) (2025-01-28)

### 📚 Documentation

* Update README to include InferenceGatewayAPI in import statements for clarity ([b6aba41](https://github.com/inference-gateway/rust-sdk/commit/b6aba41fd1beee192bf746a32de4b281b247d8fa))

### 🔧 Miscellaneous

* Update error handling to use thiserror crate and improve GatewayError structure ([fe85dcb](https://github.com/inference-gateway/rust-sdk/commit/fe85dcbfacdf5737f9c03ec23341a7254202e18f))

### ✅ Miscellaneous

* Add unit tests for GatewayError handling in InferenceGatewayClient ([6b7e6d4](https://github.com/inference-gateway/rust-sdk/commit/6b7e6d49494c08884e3dd93ff50406eda3e8cae5))

## [0.5.2](https://github.com/inference-gateway/rust-sdk/compare/0.5.1...0.5.2) (2025-01-28)

### 🐛 Bug Fixes

* Update model structure to use 'name' instead of 'id' for consistency ([3e0ea86](https://github.com/inference-gateway/rust-sdk/commit/3e0ea86fb9f9daedb6f256c149adf0f7fbf27349))

### 📚 Documentation

* **fix:** Update README to log model 'name' instead of 'id' for consistency ([4dba8fe](https://github.com/inference-gateway/rust-sdk/commit/4dba8fe7391226d3b0b33a70393b86f00a4c867d))

## [0.5.1](https://github.com/inference-gateway/rust-sdk/compare/0.5.0...0.5.1) (2025-01-28)

### 🔧 Miscellaneous

* Update README to replace Role with MessageRole for consistency ([f491774](https://github.com/inference-gateway/rust-sdk/commit/f4917745d9e8e993fa3b2a6b2475453f99eb999a))

## [0.5.0](https://github.com/inference-gateway/rust-sdk/compare/0.4.0...0.5.0) (2025-01-28)

### ✨ Features

* Implement custom error handling for Inference Gateway API ([ab8c732](https://github.com/inference-gateway/rust-sdk/commit/ab8c732921f7da799e673f529575f24e7e809135))

### 📚 Documentation

* Add static analysis step to CONTRIBUTING.md ([8000794](https://github.com/inference-gateway/rust-sdk/commit/8000794e8ba98f5f1c92060e11467e1d983adb79))
* **openapi:** Download the latest openapi spec from inference-gateway ([c49a9e6](https://github.com/inference-gateway/rust-sdk/commit/c49a9e6fab6293bc025ff10a2eaeddc66d4b1d38))
* Update CONTRIBUTING.md to reflect new branch naming and task commands ([0196eef](https://github.com/inference-gateway/rust-sdk/commit/0196eefba4f050e17861c71212bb0022619115b3))

### 🔧 Miscellaneous

* Rename Role to MessageRole enum for consistency with openapi ([f97d44b](https://github.com/inference-gateway/rust-sdk/commit/f97d44bdc26348518561551285872fc22af6a065))

## [0.4.0](https://github.com/inference-gateway/rust-sdk/compare/0.3.0...0.4.0) (2025-01-28)

### ✨ Features

* Add get_provider_models method to InferenceGatewayAPI and implement it in InferenceGatewayClient ([92565a7](https://github.com/inference-gateway/rust-sdk/commit/92565a73d8842eb7cfd6a323166bd24699f6ea1d))
* Introduce Role enum for message roles and update usage in README and Message struct ([6bcfa81](https://github.com/inference-gateway/rust-sdk/commit/6bcfa8175a973b7747338a6d2ff36a68d9e276d1))

### 🐛 Bug Fixes

* Simplify provider string formatting in get_provider_models method ([e069fad](https://github.com/inference-gateway/rust-sdk/commit/e069fada1405091462f627fd7e555e4e2efe1d8d))

### 📚 Documentation

* Add CONTRIBUTING.md with guidelines for contributing to the Inference Gateway Rust SDK ([e649871](https://github.com/inference-gateway/rust-sdk/commit/e6498711fdf2f9c018359ba1a7151efc36957934))
* **fix:** Update homepage link in Cargo.toml and README.md to reflect new repository URL ([b93424a](https://github.com/inference-gateway/rust-sdk/commit/b93424a0b116ff59de51709893207b3d34e5ea85))
* **openapi:** Download the latest OpenAPI specification ([fa1edf6](https://github.com/inference-gateway/rust-sdk/commit/fa1edf62598d3192f9d69dae90819bf6da27a5f6))
* Update README.md to include examples for listing models and models by provider ([7d44bb3](https://github.com/inference-gateway/rust-sdk/commit/7d44bb3463be959465c1a1c3226f7615af3b0dbf))

### 📦 Miscellaneous

* Add lint, analyse, and test tasks to Taskfile for improved code quality ([50461a3](https://github.com/inference-gateway/rust-sdk/commit/50461a3d7b3f3769a26fef1e4c0c1d0f283d7fda))

## [0.3.0](https://github.com/inference-gateway/rust-sdk/compare/0.2.5...0.3.0) (2025-01-22)

### ✨ Features

* Add Anthropic provider to the Provider enum ([30004a5](https://github.com/inference-gateway/rust-sdk/commit/30004a591815f06b6c56a1c3f647d5504ac6bcfa))
* Add optional token support for InferenceGatewayClient requests ([9145eb7](https://github.com/inference-gateway/rust-sdk/commit/9145eb785bb4ea51ddcb31e33b233c6a0f585d62))
* Implement InferenceGatewayAPI trait for InferenceGatewayClient ([dc47832](https://github.com/inference-gateway/rust-sdk/commit/dc47832afcb50181b4c6f547e7aeb1a8062d6638))

### 👷 CI

* Enhance release workflow with error handling for actual run of semantic-release ([34279b8](https://github.com/inference-gateway/rust-sdk/commit/34279b8931ddf5e00fb7721d6bcf91811c154261))
* Fix syntax in release workflow for semantic-release execution ([3b94bbc](https://github.com/inference-gateway/rust-sdk/commit/3b94bbc6b07d876567395bc5c5699e9b9a2f581a))
* Remove debug output from release workflow ([a7d03ad](https://github.com/inference-gateway/rust-sdk/commit/a7d03ad97962e68afaf38ba4ed73d1a05f2f6cf8))

### 📚 Documentation

* Enhance InferenceGatewayAPI with health check and detailed documentation ([c70a9e1](https://github.com/inference-gateway/rust-sdk/commit/c70a9e178dae7fd311f100e41fc0b0e98cfd12c4))

## [0.2.5](https://github.com/inference-gateway/rust-sdk/compare/0.2.4...0.2.5) (2025-01-21)

### 👷 CI

* Improve version extraction from dry run output in release workflow ([728b100](https://github.com/inference-gateway/rust-sdk/commit/728b100a26bd7de70f0ed86d5a754eede1b68161))

## [0.2.4](https://github.com/inference-gateway/rust-sdk/compare/0.2.3...0.2.4) (2025-01-21)

### 👷 CI

* Fix dry-run output handling in release workflow ([f822fda](https://github.com/inference-gateway/rust-sdk/commit/f822fda4b9948c91ea6850f6c948dd82eb415a02))
* Refactor release workflow to improve dry-run output handling ([79999b4](https://github.com/inference-gateway/rust-sdk/commit/79999b4cf1a8bb76ca1e1f765b2b8f4305c4e998))
* Update semantic-release version and improve release condition checks ([813a6ff](https://github.com/inference-gateway/rust-sdk/commit/813a6ff53288f208565ffeeaabf2f33e3a9af285))

## [0.2.3](https://github.com/inference-gateway/rust-sdk/compare/0.2.2...0.2.3) (2025-01-21)

### 👷 CI

* Add debug output to release workflow for better visibility ([2264a48](https://github.com/inference-gateway/rust-sdk/commit/2264a4845da865c605707e1b04c9d1377b140613))

## [0.2.2](https://github.com/inference-gateway/rust-sdk/compare/0.2.1...0.2.2) (2025-01-21)

### 👷 CI

* Enhance release workflow to output new version and publish conditionally ([424b92d](https://github.com/inference-gateway/rust-sdk/commit/424b92dc805d0fd507fb4465f1be9bd3b2af6054))

## [0.2.1](https://github.com/inference-gateway/rust-sdk/compare/0.2.0...0.2.1) (2025-01-21)

### 🐛 Bug Fixes

* Update README and lib.rs to include content in response and improve logging ([97e2a29](https://github.com/inference-gateway/rust-sdk/commit/97e2a2941e6912339ac4c8bfb7c24457728088d9))

## [0.2.0](https://github.com/inference-gateway/rust-sdk/compare/0.1.4...0.2.0) (2025-01-21)

### ✨ Features

* Add Taskfile for OpenAPI specification download and update devcontainer configuration ([7ea7473](https://github.com/inference-gateway/rust-sdk/commit/7ea7473e557405a3e856b77deaebe3096d30c613))
* Enhance content generation with structured messages and logging ([de4e8a7](https://github.com/inference-gateway/rust-sdk/commit/de4e8a74fb128f961854954785c462dd0db05bb6))

### 🔧 Miscellaneous

* Update OpenAPI specification from main repo ([c9c92f6](https://github.com/inference-gateway/rust-sdk/commit/c9c92f6b56afefa5de237752265f083c9be6c159))

## [0.1.4](https://github.com/inference-gateway/rust-sdk/compare/0.1.3...0.1.4) (2025-01-20)

### 🐛 Bug Fixes

* Correct launch.json path in devcontainer configuration ([86717c4](https://github.com/inference-gateway/rust-sdk/commit/86717c4f49c1b5b87cecfc33e19f62c5e93c58f0))

## [0.1.3](https://github.com/inference-gateway/rust-sdk/compare/0.1.2...0.1.3) (2025-01-20)

### ♻️ Improvements

* Update repository URLs in configuration and changelog ([586febf](https://github.com/inference-gateway/rust-sdk/commit/586febf9cddf7268e87153de45e3f6a72bcb851d))

## [0.1.2](https://github.com/inference-gateway/rust-sdk/compare/0.1.1...0.1.2) (2025-01-20)

### 👷 CI

- Enhance GitHub release configuration with asset management and custom release name ([da054cf](https://github.com/inference-gateway/rust-sdk/commit/da054cf30788d6179336307e4f957f6051ba5d44))

### 📚 Documentation

- Keep it simple ([17d7b79](https://github.com/inference-gateway/rust-sdk/commit/17d7b792201a3bfc735da913b60e3c23b7d0314c))

## [0.1.1](https://github.com/inference-gateway/rust-sdk/compare/0.1.0...0.1.1) (2025-01-20)

### 👷 CI

- Reintroduce publish job in release workflow for crates.io and reverse the order ([734875b](https://github.com/inference-gateway/rust-sdk/commit/734875bb64098c3e78be713d9da52a567a646482))
- Remove initialVersion from release configuration ([50ec13c](https://github.com/inference-gateway/rust-sdk/commit/50ec13c335ea895b52cb2a8c5942ed4998a0c15f))
- Simplify semantic-release command in release workflow ([c973164](https://github.com/inference-gateway/rust-sdk/commit/c97316421e5d05a0a2d6476169ba8f316bbff09e))
