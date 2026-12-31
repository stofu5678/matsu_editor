# Changelog

## [0.37.0](https://github.com/stofu5678/matsu_editor/compare/v0.36.0...v0.37.0) (2026-12-31)


### Features

* **help:** show the English help on screens that are not Japanese ([#738](https://github.com/stofu5678/matsu_editor/issues/738)) ([43469e8](https://github.com/stofu5678/matsu_editor/commit/43469e8a545e512273282628642e377dafe35b58))
* **i18n:** show the names of the keys in the language of the program ([#724](https://github.com/stofu5678/matsu_editor/issues/724)) ([b12b324](https://github.com/stofu5678/matsu_editor/commit/b12b324ff1e91136c5e93bac986da99f79bd6c60))


### Bug Fixes

* ask before Save & Close drops a changed encoding, and small repairs found in the help ([#736](https://github.com/stofu5678/matsu_editor/issues/736)) ([da6bcdf](https://github.com/stofu5678/matsu_editor/commit/da6bcdf03c82ec102e2081fc54e287dae6e171c3))
* **i18n:** say what the program does, in all languages ([#723](https://github.com/stofu5678/matsu_editor/issues/723)) ([309d4a3](https://github.com/stofu5678/matsu_editor/commit/309d4a327a6611f74e293374a23410e5a16702a4))

## [0.36.0](https://github.com/stofu5678/matsu_editor/compare/v0.35.0...v0.36.0) (2026-12-30)


### Features

* **i18n:** add Brazilian Portuguese to the display languages (ADR-0036 stage 5) ([#722](https://github.com/stofu5678/matsu_editor/issues/722)) ([cea6694](https://github.com/stofu5678/matsu_editor/commit/cea669447b7f33b54ae22b3380ffa95eae6534e0))
* **i18n:** add French to the display languages (ADR-0036 stage 5) ([#717](https://github.com/stofu5678/matsu_editor/issues/717)) ([98169f5](https://github.com/stofu5678/matsu_editor/commit/98169f5bae2909c9a145875b2ac8a3ed00211cad))
* **i18n:** add German to the display languages (ADR-0036 stage 5) ([#721](https://github.com/stofu5678/matsu_editor/issues/721)) ([fdc3a22](https://github.com/stofu5678/matsu_editor/commit/fdc3a22de99f7b0589bb7b30046088936ed13436))
* **i18n:** add Korean to the display languages (ADR-0036 stage 5) ([#719](https://github.com/stofu5678/matsu_editor/issues/719)) ([606b893](https://github.com/stofu5678/matsu_editor/commit/606b893339ea96e0895aa52130aa39f380e97242))
* **i18n:** add Spanish to the display languages (ADR-0036 stage 5) ([#720](https://github.com/stofu5678/matsu_editor/issues/720)) ([1b47c0f](https://github.com/stofu5678/matsu_editor/commit/1b47c0f0db62e1f176eb64eceef3415b32481416))
* **i18n:** make room for French, Spanish, Korean, Portuguese and German (ADR-0036 stage 5) ([#713](https://github.com/stofu5678/matsu_editor/issues/713)) ([aa1e6f1](https://github.com/stofu5678/matsu_editor/commit/aa1e6f11d0328ebc64080fe4a80f055d57151e8c))


### Bug Fixes

* **deps:** update zbus and zvariant for security fixes ([#716](https://github.com/stofu5678/matsu_editor/issues/716)) ([7b82008](https://github.com/stofu5678/matsu_editor/commit/7b820088a010baa67d5ba02cd9a6c3f2f6e644d0))
* **macos:** the Save panel is in the language of the system ([#718](https://github.com/stofu5678/matsu_editor/issues/718)) ([eb339ff](https://github.com/stofu5678/matsu_editor/commit/eb339ff3ff28c737fcf4c47990e2c189c65407a0))
* **ui:** show an arrow on the lists of the settings windows ([#715](https://github.com/stofu5678/matsu_editor/issues/715)) ([2098264](https://github.com/stofu5678/matsu_editor/commit/20982643f9d30aaa0243c422375de2bfb25e95bf))

## [0.35.0](https://github.com/stofu5678/matsu_editor/compare/v0.34.0...v0.35.0) (2026-12-29)


### Features

* **i18n:** add Simplified Chinese to the display languages (ADR-0036 stage 4) ([#712](https://github.com/stofu5678/matsu_editor/issues/712)) ([da37603](https://github.com/stofu5678/matsu_editor/commit/da376035c0d60f5f81b3d58c00203010aedde35c))
* **i18n:** choose the display language in the settings and change it at once (ADR-0036 stage 3) ([#709](https://github.com/stofu5678/matsu_editor/issues/709)) ([f897701](https://github.com/stofu5678/matsu_editor/commit/f8977013bf6f3e8d20580d3a2bdcdb2cd094fb9d))
* **i18n:** follow the language of the OS at the first start (ADR-0036 stage 3) ([#708](https://github.com/stofu5678/matsu_editor/issues/708)) ([69227c0](https://github.com/stofu5678/matsu_editor/commit/69227c0c9660a8a2773c4103cbea5da1c8d2a337))
* **i18n:** have the stored default names and formats in the language of the program (ADR-0036 stage 3) ([#702](https://github.com/stofu5678/matsu_editor/issues/702)) ([b069f13](https://github.com/stofu5678/matsu_editor/commit/b069f13147b316c5cfa6910989e6dcefc902652d))
* **i18n:** prepare Simplified Chinese: the language, its fonts and Sakura's texts (ADR-0036 stage 4) ([#711](https://github.com/stofu5678/matsu_editor/issues/711)) ([0955b10](https://github.com/stofu5678/matsu_editor/commit/0955b10e42cded784a197fbeb32f011780622e0c))


### Bug Fixes

* **ai:** count only the $input that reads the text in a PowerShell line ([#706](https://github.com/stofu5678/matsu_editor/issues/706)) ([658db0e](https://github.com/stofu5678/matsu_editor/commit/658db0eb3976fd165bd892be1c3109f91be5a4ae))
* **ai:** say that the whole document is sent when nothing is selected ([#704](https://github.com/stofu5678/matsu_editor/issues/704)) ([cb7f6ff](https://github.com/stofu5678/matsu_editor/commit/cb7f6ff22454b1c240bfb2322d1144d3fbad04a1))
* **i18n:** correct the English texts, and a few Japanese ones ([#710](https://github.com/stofu5678/matsu_editor/issues/710)) ([4a6ba1e](https://github.com/stofu5678/matsu_editor/commit/4a6ba1e5e544e265c29df04b93d81f8e47be97bc))
* **ui:** show the whole of the numbers, labels and rows in the dialogs ([#705](https://github.com/stofu5678/matsu_editor/issues/705)) ([dcf61bc](https://github.com/stofu5678/matsu_editor/commit/dcf61bc0090d66995d53bb727e76e8f43962dc8b))

## [0.34.0](https://github.com/stofu5678/matsu_editor/compare/v0.33.0...v0.34.0) (2026-12-29)


### Features

* **i18n:** take the file, tab and window messages from the language files (ADR-0036 stage 2e) ([#700](https://github.com/stofu5678/matsu_editor/issues/700)) ([a27e540](https://github.com/stofu5678/matsu_editor/commit/a27e5407b70206db3a2bacf956afdfbee5ec1f7b))
* **i18n:** take the macro, plugin and system messages from the language files (ADR-0036 stage 2e) ([#697](https://github.com/stofu5678/matsu_editor/issues/697)) ([cccdfe9](https://github.com/stofu5678/matsu_editor/commit/cccdfe9e014c678d7661741c1cb45aee308e842d))
* **i18n:** take the one-liner, AI, database and shell texts from the language files (ADR-0036 stage 2d) ([#695](https://github.com/stofu5678/matsu_editor/issues/695)) ([4b15c11](https://github.com/stofu5678/matsu_editor/commit/4b15c11be7f13ff7786b1b54174168fcbcfe2b48))
* **i18n:** take the outline, compare and history dialogs from the language files (ADR-0036 stage 2d) ([#693](https://github.com/stofu5678/matsu_editor/issues/693)) ([a45bcc4](https://github.com/stofu5678/matsu_editor/commit/a45bcc4904ea9f84954d9f97e42ad6f2b15230e2))
* **i18n:** take the print, font, type list and profile dialogs from the language files (ADR-0036 stage 2d) ([#694](https://github.com/stofu5678/matsu_editor/issues/694)) ([df9d54b](https://github.com/stofu5678/matsu_editor/commit/df9d54b6e135c7cbe60674eab862c1971769f875))
* **i18n:** take the search, Grep and tag dialogs from the language files (ADR-0036 stage 2d) ([#692](https://github.com/stofu5678/matsu_editor/issues/692)) ([546e90d](https://github.com/stofu5678/matsu_editor/commit/546e90def85762d4ede3abdaa56c31492775a8ae))


### Bug Fixes

* **ai:** give the text to the tool in PowerShell and turn its tools off in every shell ([#699](https://github.com/stofu5678/matsu_editor/issues/699)) ([3e73b70](https://github.com/stofu5678/matsu_editor/commit/3e73b70b8a3ec89065db545d23967e6e6a8665d5))
* **database:** repair what real psql, mysql, mariadb and sqlite3 clients showed ([#701](https://github.com/stofu5678/matsu_editor/issues/701)) ([5d1b6f8](https://github.com/stofu5678/matsu_editor/commit/5d1b6f8573f4e35d8e57002eb6671f49b3f7f667))

## [0.33.0](https://github.com/stofu5678/matsu_editor/compare/v0.32.0...v0.33.0) (2026-12-29)


### Features

* **i18n:** take the color and regex pages of the type settings from the language files (ADR-0036 stage 2c) ([#688](https://github.com/stofu5678/matsu_editor/issues/688)) ([cfe18c1](https://github.com/stofu5678/matsu_editor/commit/cfe18c1ed9b53f05f0b15f5fd4957a48328fe366))
* **i18n:** take the editing pages of the settings from the language files (ADR-0036 stage 2b) ([#685](https://github.com/stofu5678/matsu_editor/issues/685)) ([95c2e26](https://github.com/stofu5678/matsu_editor/commit/95c2e26f1dd996cc47406f5c410fcafc6a6c76bf))
* **i18n:** take the other pages of the type settings from the language files (ADR-0036 stage 2c) ([#690](https://github.com/stofu5678/matsu_editor/issues/690)) ([5d9c8cb](https://github.com/stofu5678/matsu_editor/commit/5d9c8cb93270c8e69976127f4290489676bc84d1))
* **i18n:** take the tool pages of the settings from the language files (ADR-0036 stage 2b) ([#686](https://github.com/stofu5678/matsu_editor/issues/686)) ([b3c1934](https://github.com/stofu5678/matsu_editor/commit/b3c193424d3869c19e956b4ea9b3e1f10079ed55))
* **i18n:** take the view pages of the settings from the language files (ADR-0036 stage 2b) ([#684](https://github.com/stofu5678/matsu_editor/issues/684)) ([acdc969](https://github.com/stofu5678/matsu_editor/commit/acdc969424e963419108bbb2314269f213ef6890))


### Bug Fixes

* **settings:** wrap a label that is wider than its column ([#689](https://github.com/stofu5678/matsu_editor/issues/689)) ([ea0e9ec](https://github.com/stofu5678/matsu_editor/commit/ea0e9ec4d18aa0f288e006ba84a98397d1e5e96d))

## [0.32.0](https://github.com/stofu5678/matsu_editor/compare/v0.31.0...v0.32.0) (2026-12-28)


### Features

* **i18n:** add the text mechanism and translate the run dialog (ADR-0036 stage 1) ([#676](https://github.com/stofu5678/matsu_editor/issues/676)) ([d54d5ff](https://github.com/stofu5678/matsu_editor/commit/d54d5ff62d81d61b8f827c3251eba27f3479d00d))
* **i18n:** let the settings dialog hold text keys (ADR-0036 stage 2b) ([#682](https://github.com/stofu5678/matsu_editor/issues/682)) ([6251eec](https://github.com/stofu5678/matsu_editor/commit/6251eeca7bf472182b86445faf25f53c6f039650))
* **i18n:** take popup menus, bars and key names from the language files (ADR-0036 stage 2a) ([#680](https://github.com/stofu5678/matsu_editor/issues/680)) ([0a40829](https://github.com/stofu5678/matsu_editor/commit/0a40829f423aabba89f8caae569731a0a75bb461))
* **i18n:** take the names of functions and menus from the language files (ADR-0036 stage 2a) ([#681](https://github.com/stofu5678/matsu_editor/issues/681)) ([eb8e47a](https://github.com/stofu5678/matsu_editor/commit/eb8e47a66e215c7ddc69082ceea4dea00daff6eb))


### Bug Fixes

* **menu:** make every access key of the menus work ([#683](https://github.com/stofu5678/matsu_editor/issues/683)) ([877ced2](https://github.com/stofu5678/matsu_editor/commit/877ced20882a5b6239318fd37890ed94f40d0736))


### Performance Improvements

* **config:** build the built-in types and keyword sets once ([#670](https://github.com/stofu5678/matsu_editor/issues/670)) ([b09dee1](https://github.com/stofu5678/matsu_editor/commit/b09dee12461738a7c1cdd2034bee826480cecb57))

## [0.31.0](https://github.com/stofu5678/matsu_editor/compare/v0.30.0...v0.31.0) (2026-12-28)


### Features

* **config:** read bIniReadOnly and never write matsu.ini when it is set ([#648](https://github.com/stofu5678/matsu_editor/issues/648)) ([7211961](https://github.com/stofu5678/matsu_editor/commit/72119614475dd992cce1b1b7833a3cc75774edda))
* **encoding:** write best-fit characters as Windows does when saving in a code page ([#647](https://github.com/stofu5678/matsu_editor/issues/647)) ([11bca0d](https://github.com/stofu5678/matsu_editor/commit/11bca0df6006eba23d8c9509bb367e973625d87a))


### Bug Fixes

* **deps:** update rquickjs, serde_json and zbus for security fixes ([#665](https://github.com/stofu5678/matsu_editor/issues/665)) ([e279058](https://github.com/stofu5678/matsu_editor/commit/e2790580faeea0d10dd3f64d93c2e5eb10f51a1b))
* **encoding:** read and write code pages 28597 and 28599 as Windows does ([#651](https://github.com/stofu5678/matsu_editor/issues/651)) ([9ed444d](https://github.com/stofu5678/matsu_editor/commit/9ed444d4e4f3e382e143021fbb896863e0ad4a9f))


### Performance Improvements

* **save:** count silent best-fit replacements without extra encodes or allocations ([#650](https://github.com/stofu5678/matsu_editor/issues/650)) ([a2c279d](https://github.com/stofu5678/matsu_editor/commit/a2c279dedcdfb8b4aa37a6a7feb01be2ed44ac51))

## [0.30.0](https://github.com/stofu5678/matsu_editor/compare/v0.29.2...v0.30.0) (2026-11-30)


### Features

* **associations:** declare the types on Linux and make MATSU the default from the type list ([#628](https://github.com/stofu5678/matsu_editor/issues/628)) ([f504a01](https://github.com/stofu5678/matsu_editor/commit/f504a019ffa5e4fc23419ff2b7a0b8e57e46b681))
* **associations:** declare the types on macOS and make MATSU the default from the type list ([#638](https://github.com/stofu5678/matsu_editor/issues/638)) ([025122e](https://github.com/stofu5678/matsu_editor/commit/025122eda05ade3c9a1b2f0884eacd1113f2fbd5))
* **config:** read matsu.exe.ini next to the program ([#629](https://github.com/stofu5678/matsu_editor/issues/629)) ([a56740c](https://github.com/stofu5678/matsu_editor/commit/a56740c280580ed7e325e379599a034e32cbe329))
* **drive:** tell removable drives on Linux from /sys ([#640](https://github.com/stofu5678/matsu_editor/issues/640)) ([8e5611d](https://github.com/stofu5678/matsu_editor/commit/8e5611dcfb7f8ce2516851bb460bf108f90ef208))
* **file:** keep extended attributes and, on Windows, the creation time, streams and ACL when a save replaces a file ([#637](https://github.com/stofu5678/matsu_editor/issues/637)) ([a72d7d0](https://github.com/stofu5678/matsu_editor/commit/a72d7d0e13a58a8cdcd9c1a266a6ad7831bab2c2))
* **file:** treat two names of one file as one open file ([#641](https://github.com/stofu5678/matsu_editor/issues/641)) ([8317a05](https://github.com/stofu5678/matsu_editor/commit/8317a05656c0222561f5324f53257ae06a126b83))
* **file:** write in place, after a copy, when a file has hard links or its folder is read-only ([#631](https://github.com/stofu5678/matsu_editor/issues/631)) ([f1f9e69](https://github.com/stofu5678/matsu_editor/commit/f1f9e695791668a9e868eb1ccafc590cdee57984))
* **print:** measure the print font on macOS and in the PDF, and centre headers and footers ([#639](https://github.com/stofu5678/matsu_editor/issues/639)) ([b300c1f](https://github.com/stofu5678/matsu_editor/commit/b300c1fbc2bf19cee1b834adc779d3f839176e6c))
* **print:** place characters by their measured width in the print font ([#634](https://github.com/stofu5678/matsu_editor/issues/634)) ([282b22f](https://github.com/stofu5678/matsu_editor/commit/282b22f07747582255f234d2ca0042e1132c569b))


### Bug Fixes

* **build:** build the C sources with GCC 15 ([#627](https://github.com/stofu5678/matsu_editor/issues/627)) ([b582a5c](https://github.com/stofu5678/matsu_editor/commit/b582a5c7ce79c4499b9b4cc3e644052d8fd2ad63))

## [0.29.2](https://github.com/stofu5678/matsu_editor/compare/v0.29.1...v0.29.2) (2026-11-29)


### Bug Fixes

* **grep:** keep the owner and group, and leave a file that changed during the replace ([#625](https://github.com/stofu5678/matsu_editor/issues/625)) ([d16b09c](https://github.com/stofu5678/matsu_editor/commit/d16b09c9012d091225f34e4a928614837025ec43))


### Performance Improvements

* **file:** save huge files faster ([#623](https://github.com/stofu5678/matsu_editor/issues/623)) ([8a38c77](https://github.com/stofu5678/matsu_editor/commit/8a38c771b868723aa4786a8eaa53c5d525f9bb57))
* **search:** search huge files faster ([#624](https://github.com/stofu5678/matsu_editor/issues/624)) ([a0cf68c](https://github.com/stofu5678/matsu_editor/commit/a0cf68c2a45e73cbf3801068b6e694e2eeca3585))

## [0.29.1](https://github.com/stofu5678/matsu_editor/compare/v0.29.0...v0.29.1) (2026-11-29)


### Bug Fixes

* **huge:** stop decoding a whole long line for the IME and the line commands ([#609](https://github.com/stofu5678/matsu_editor/issues/609)) ([be7b4ca](https://github.com/stofu5678/matsu_editor/commit/be7b4cacd27f2edcff45d1654aa05de490b1e04e))
* **view:** keep an exact vertical position in documents with very many rows ([#613](https://github.com/stofu5678/matsu_editor/issues/613)) ([32aec2a](https://github.com/stofu5678/matsu_editor/commit/32aec2ab25262f854fb6e979a04f8e9721d3e428))


### Performance Improvements

* **grep:** replace in huge files without reading them whole ([#611](https://github.com/stofu5678/matsu_editor/issues/611)) ([0f3db10](https://github.com/stofu5678/matsu_editor/commit/0f3db10691c44a8e31cffdbeec0f1d39c364890a))
* **layout:** fold very long lines of normal documents in fixed rows and read only what a key needs ([#615](https://github.com/stofu5678/matsu_editor/issues/615)) ([381851b](https://github.com/stofu5678/matsu_editor/commit/381851b2f0f34191c65de069c731f92c88d2527c))
* **layout:** keep no row count per line for huge files ([#608](https://github.com/stofu5678/matsu_editor/issues/608)) ([54b18df](https://github.com/stofu5678/matsu_editor/commit/54b18df43a2f0ba562ae2f46d2817cbc7f377a35))

## [0.29.0](https://github.com/stofu5678/matsu_editor/compare/v0.28.0...v0.29.0) (2026-11-27)


### Features

* **encoding:** save in code pages 51932 and 20932 ([#600](https://github.com/stofu5678/matsu_editor/issues/600)) ([898904f](https://github.com/stofu5678/matsu_editor/commit/898904f994ad5c42d6ec422836d2cf4b684830f9))
* **types:** associate file types with MATSU Editor on Windows ([#603](https://github.com/stofu5678/matsu_editor/issues/603)) ([a7b7cd5](https://github.com/stofu5678/matsu_editor/commit/a7b7cd57fead89b0b6b43cb1d644da3961acc0ff))
* **windows:** remove the type list's file associations on uninstall ([#605](https://github.com/stofu5678/matsu_editor/issues/605)) ([57ec3cb](https://github.com/stofu5678/matsu_editor/commit/57ec3cb9c0799b9916894200d771131ddccfca45))


### Bug Fixes

* **edit:** keep the typed order in a zero-width box over wrapped rows of one line ([#602](https://github.com/stofu5678/matsu_editor/issues/602)) ([6eb7df1](https://github.com/stofu5678/matsu_editor/commit/6eb7df1faa72c07bbbf6a99098cc4c7d904a3303))

## [0.28.0](https://github.com/stofu5678/matsu_editor/compare/v0.27.3...v0.28.0) (2026-11-26)


### Features

* **dialogs:** add the profile manager ([#596](https://github.com/stofu5678/matsu_editor/issues/596)) ([9116387](https://github.com/stofu5678/matsu_editor/commit/911638752311042e2ae4ed71d639d7b40800e53e))
* **search:** add Migemo to the incremental search, with the user's DLL and dictionary ([#595](https://github.com/stofu5678/matsu_editor/issues/595)) ([857a415](https://github.com/stofu5678/matsu_editor/commit/857a415189107d8df15f27ecfca50c2a001168c0))


### Bug Fixes

* **edit:** insert into a box just begun by Shift+F6, also in overwrite mode ([#594](https://github.com/stofu5678/matsu_editor/issues/594)) ([953e277](https://github.com/stofu5678/matsu_editor/commit/953e277b76c100d7dbf922b032bb3d0f491f6e21))

## [0.27.3](https://github.com/stofu5678/matsu_editor/compare/v0.27.2...v0.27.3) (2026-11-25)


### Bug Fixes

* **huge:** limit the copy of a selection to 256 MiB and stop decoding very long lines whole ([#590](https://github.com/stofu5678/matsu_editor/issues/590)) ([20c80a0](https://github.com/stofu5678/matsu_editor/commit/20c80a07f255f561a48d6225f108941bdc333e7d))
* **view:** let a box corner stand in the gap of a wrapped row ([#589](https://github.com/stofu5678/matsu_editor/issues/589)) ([8b908fe](https://github.com/stofu5678/matsu_editor/commit/8b908fe3c4595e868d12fa7f1ad4125a56b931fe))

## [0.27.2](https://github.com/stofu5678/matsu_editor/compare/v0.27.1...v0.27.2) (2026-11-25)


### Bug Fixes

* **dialog:** let an access key or a click on a radio button take the focus, and mark its disabled buttons ([#585](https://github.com/stofu5678/matsu_editor/issues/585)) ([da4d15e](https://github.com/stofu5678/matsu_editor/commit/da4d15e487cf6743775141362395180ded705a85))
* **dialog:** make the buttons of the type import question tab stops and its colors a closed drop-down ([#586](https://github.com/stofu5678/matsu_editor/issues/586)) ([b230aed](https://github.com/stofu5678/matsu_editor/commit/b230aed321994060ba36472713e74e9fb7bf91df))

## [0.27.1](https://github.com/stofu5678/matsu_editor/compare/v0.27.0...v0.27.1) (2026-11-25)


### Bug Fixes

* **dialog:** make the button radio groups of five panels real radio groups, and the window kind a drop-down ([#580](https://github.com/stofu5678/matsu_editor/issues/580)) ([1c06bfb](https://github.com/stofu5678/matsu_editor/commit/1c06bfb82eb1c8f1d00f086b87e85dfef846393c))
* **view:** keep the end of a wrapped row for the ends of a selection ([#581](https://github.com/stofu5678/matsu_editor/issues/581)) ([90b9dd0](https://github.com/stofu5678/matsu_editor/commit/90b9dd010d156959151d194c5acdecadc305a0ca))

## [0.27.0](https://github.com/stofu5678/matsu_editor/compare/v0.26.0...v0.27.0) (2026-11-24)


### Features

* **view:** keep the caret at the end of a wrapped row in every mode ([#575](https://github.com/stofu5678/matsu_editor/issues/575)) ([2151ce4](https://github.com/stofu5678/matsu_editor/commit/2151ce460dc3e32580e08900ff91329df7c9f30d))


### Bug Fixes

* **dialog:** move and choose within a group of radio buttons with the arrow keys ([#577](https://github.com/stofu5678/matsu_editor/issues/577)) ([5962b32](https://github.com/stofu5678/matsu_editor/commit/5962b328b597b585876a75315ae5a829073e1ef2))
* **search:** put the row of an open history list in the box as the arrows move ([#576](https://github.com/stofu5678/matsu_editor/issues/576)) ([3bef702](https://github.com/stofu5678/matsu_editor/commit/3bef70284f5c42bfa58fb05a4ec123b07f193319))

## [0.26.0](https://github.com/stofu5678/matsu_editor/compare/v0.25.0...v0.26.0) (2026-11-24)


### Features

* **plugin:** give plugin events to the saves and reads of a macro ([#573](https://github.com/stofu5678/matsu_editor/issues/573)) ([8f105dd](https://github.com/stofu5678/matsu_editor/commit/8f105dd67a9129ff10f94c6861bbe1d0c260d843))
* **view:** let the free cursor stand in the gap after a wrapped row ([#572](https://github.com/stofu5678/matsu_editor/issues/572)) ([701c4f4](https://github.com/stofu5678/matsu_editor/commit/701c4f40e9f82528f1906b52b42f189e0aa9174b))


### Bug Fixes

* **dialog:** step a held Up or Down key in a number box like Windows and line the number up ([#569](https://github.com/stofu5678/matsu_editor/issues/569)) ([f35e78f](https://github.com/stofu5678/matsu_editor/commit/f35e78f73cb76beec52d18fcc24216ac3893722b))
* **search:** draw the jump panel's units as radio buttons and widen the line number box ([#568](https://github.com/stofu5678/matsu_editor/issues/568)) ([764e906](https://github.com/stofu5678/matsu_editor/commit/764e906d91bb1f690bb4e31c93c8e21de025a746))
* **search:** keep the history arrow of a combo box out of the Tab order ([#570](https://github.com/stofu5678/matsu_editor/issues/570)) ([4cf9ed3](https://github.com/stofu5678/matsu_editor/commit/4cf9ed329c67191db0e00f0d103066425d579c62))

## [0.25.0](https://github.com/stofu5678/matsu_editor/compare/v0.24.0...v0.25.0) (2026-11-24)


### Features

* **macro:** read the lock argument of the box moves and bAutoColmnPaste ([#563](https://github.com/stofu5678/matsu_editor/issues/563)) ([a35bcb0](https://github.com/stofu5678/matsu_editor/commit/a35bcb0a649c69cf5d1991e07337df09f8be7804))
* **macro:** record every panel jump as Jump and let a macro's Jump set the panel's unit ([#559](https://github.com/stofu5678/matsu_editor/issues/559)) ([666b2f2](https://github.com/stofu5678/matsu_editor/commit/666b2f27b30b19ec196c95f7629e4cc2a11bfd23))
* **search:** close the replace panel after replace all ([#560](https://github.com/stofu5678/matsu_editor/issues/560)) ([aa211bc](https://github.com/stofu5678/matsu_editor/commit/aa211bc7e8bd2f1c70d60ec101ff2591b4558a2b))
* **view:** move a held left or right key by nRepeatedMoveCaretNum columns ([#562](https://github.com/stofu5678/matsu_editor/issues/562)) ([10db121](https://github.com/stofu5678/matsu_editor/commit/10db12120cfc9e9ff8778be67100118e9f67409f))


### Bug Fixes

* **search:** start replace and replace all with the search of the other windows ([#558](https://github.com/stofu5678/matsu_editor/issues/558)) ([211fd68](https://github.com/stofu5678/matsu_editor/commit/211fd683daa90ddecb1c66d2c0bb6c4a4de2cb0b))

## [0.24.0](https://github.com/stofu5678/matsu_editor/compare/v0.23.0...v0.24.0) (2026-11-21)


### Features

* **history:** sort the history list by column, add its right-click menu and the refresh notice ([#553](https://github.com/stofu5678/matsu_editor/issues/553)) ([228f4b5](https://github.com/stofu5678/matsu_editor/commit/228f4b5a7c9b0b86534b4ffca3a5e4f99f110ea4))
* **search:** choose the unit of the line number in the jump panel ([#551](https://github.com/stofu5678/matsu_editor/issues/551)) ([9ab753a](https://github.com/stofu5678/matsu_editor/commit/9ab753a814b8fc8766dba0072d1317ab090d11d5))


### Bug Fixes

* **platform:** retry a refused flock briefly before reporting another program's lock ([#549](https://github.com/stofu5678/matsu_editor/issues/549)) ([90b20ea](https://github.com/stofu5678/matsu_editor/commit/90b20eae3eacbb3b2f6e669823f500513f09c26c))
* **plugin:** call the plugin events for the window or tab that a Grep fills ([#550](https://github.com/stofu5678/matsu_editor/issues/550)) ([09cc14e](https://github.com/stofu5678/matsu_editor/commit/09cc14e0f3870c596dd9722023c3d33de6f60f96))
* **plugin:** write Sakura's header line in the plugin option file ([#552](https://github.com/stofu5678/matsu_editor/issues/552)) ([594a74d](https://github.com/stofu5678/matsu_editor/commit/594a74d7d5709b7303b56df8c3bea8c7ae2212a1))

## [0.23.0](https://github.com/stofu5678/matsu_editor/compare/v0.22.0...v0.23.0) (2026-11-21)


### Features

* **edit:** make the box select lock setting work ([#541](https://github.com/stofu5678/matsu_editor/issues/541)) ([7e60aac](https://github.com/stofu5678/matsu_editor/commit/7e60aac2a26e43a62d3b6a551c69a9c8beab9829))
* **ui:** repeat a held spin arrow, and access keys that move the focus to combo and list boxes ([#547](https://github.com/stofu5678/matsu_editor/issues/547)) ([a5c8bbc](https://github.com/stofu5678/matsu_editor/commit/a5c8bbc0a6228212ba7f3068ea5a7e7bafcb74a0))
* **view:** draw the background image in the minimap ([#544](https://github.com/stofu5678/matsu_editor/issues/544)) ([3f6e728](https://github.com/stofu5678/matsu_editor/commit/3f6e728a9b47e82ed4b78ed7e4a6106a406b9c73))


### Bug Fixes

* **file:** copy the backup of a big save off the UI thread ([#542](https://github.com/stofu5678/matsu_editor/issues/542)) ([e140761](https://github.com/stofu5678/matsu_editor/commit/e140761739947910feef19a34fe5bfac4fe30cfb))
* **history:** decide the type from the history before the file is read ([#539](https://github.com/stofu5678/matsu_editor/issues/539)) ([04dee04](https://github.com/stofu5678/matsu_editor/commit/04dee049f68fc7fb7616b863db8ec7c29e29d759))
* **plugin:** call the plugin events after the Grep dialog of -GREPDLG ([#543](https://github.com/stofu5678/matsu_editor/issues/543)) ([7a9a3d8](https://github.com/stofu5678/matsu_editor/commit/7a9a3d86ef9bc398e40787ee74448b07e88cd643))

## [0.22.0](https://github.com/stofu5678/matsu_editor/compare/v0.21.0...v0.22.0) (2026-11-19)


### Features

* **view:** add pointer shapes, Esc and edge scrolling for text drags, and the small mouse rules ([#532](https://github.com/stofu5678/matsu_editor/issues/532)) ([899091c](https://github.com/stofu5678/matsu_editor/commit/899091c23e812486583491350fa93cc717ab3b4f))


### Bug Fixes

* **plugin:** keep the commands of a disabled plugin in menus, keys and the toolbar ([#534](https://github.com/stofu5678/matsu_editor/issues/534)) ([e4fd89b](https://github.com/stofu5678/matsu_editor/commit/e4fd89b9a504d6250927b08f25058e41b05bd641))
* **ui:** name the lists and dialogs of the search, grep, diff, exec and one-liner panels for screen readers ([#533](https://github.com/stofu5678/matsu_editor/issues/533)) ([b0061c0](https://github.com/stofu5678/matsu_editor/commit/b0061c093e5f5e34f5443141e3c05185558c94aa))

## [0.21.0](https://github.com/stofu5678/matsu_editor/compare/v0.20.0...v0.21.0) (2026-11-19)


### Features

* **file:** save a big document on a background thread with progress and cancel ([#519](https://github.com/stofu5678/matsu_editor/issues/519)) ([831578e](https://github.com/stofu5678/matsu_editor/commit/831578ebcc1cdf12fd2710fa027e67186a28dfa6))
* **help:** add the help buttons of the dialogs and the ReadMe of the plugin options ([#526](https://github.com/stofu5678/matsu_editor/issues/526)) ([07e63bc](https://github.com/stofu5678/matsu_editor/commit/07e63bcc183061bad7cc5198cfb9cbd7752a8355))
* **history:** add the search, replace, Grep, command and current folder tabs to the history window ([#529](https://github.com/stofu5678/matsu_editor/issues/529)) ([92a2de4](https://github.com/stofu5678/matsu_editor/commit/92a2de44204a0a366598e45f9f6d48eadafe90be))
* **print:** add the printer button of the preview bar and open the print dialog on the paper of the setting ([#527](https://github.com/stofu5678/matsu_editor/issues/527)) ([2269331](https://github.com/stofu5678/matsu_editor/commit/22693318736cab39b81558686276a463a32339f2))
* **ui:** add the spin buttons of Sakura's number boxes ([#528](https://github.com/stofu5678/matsu_editor/issues/528)) ([af43e01](https://github.com/stofu5678/matsu_editor/commit/af43e01f8c90f16ffd083e4b917ce00653f8ee00))


### Bug Fixes

* **commands:** number the copied lines by layout row with the type's width ([#523](https://github.com/stofu5678/matsu_editor/issues/523)) ([a7bb2ca](https://github.com/stofu5678/matsu_editor/commit/a7bb2cada56bdf315b87c6e8453a56d888d27f1d))
* **grep:** detect each file's encoding with the settings of its type ([#524](https://github.com/stofu5678/matsu_editor/issues/524)) ([120accc](https://github.com/stofu5678/matsu_editor/commit/120acccf642f560d839392613758819bed0bfd25))
* **print:** keep the layouts of the macOS print panel and lay out the turned paper ahead ([#530](https://github.com/stofu5678/matsu_editor/issues/530)) ([69f6dc7](https://github.com/stofu5678/matsu_editor/commit/69f6dc734918fafab510e2cdcb368619d33cd8e9))
* **ui:** name the browse buttons of the file tree dialog ([#525](https://github.com/stofu5678/matsu_editor/issues/525)) ([dcfe22f](https://github.com/stofu5678/matsu_editor/commit/dcfe22f5af4661555b1c8472e48f2aae6867ffe8))

## [0.20.0](https://github.com/stofu5678/matsu_editor/compare/v0.19.0...v0.20.0) (2026-11-18)


### Features

* **history:** restore the type of a file from the history and add the excluded paths tab ([#514](https://github.com/stofu5678/matsu_editor/issues/514)) ([464c8b3](https://github.com/stofu5678/matsu_editor/commit/464c8b3ce88d639e11ebcb62dcdee4f17bd6fb34))
* **settings:** make the switch to take the search of other views work ([#513](https://github.com/stofu5678/matsu_editor/issues/513)) ([e09ab02](https://github.com/stofu5678/matsu_editor/commit/e09ab02cf06b5f2b03befb405d62455746251d41))


### Bug Fixes

* **cli:** look for unquoted names with blanks, refuse invalid names, read the program name and -TYPE ([#521](https://github.com/stofu5678/matsu_editor/issues/521)) ([b89b911](https://github.com/stofu5678/matsu_editor/commit/b89b9111b4080897e46d3f08b397db143848f116))
* **file:** check that a file can be read before loading it ([#512](https://github.com/stofu5678/matsu_editor/issues/512)) ([08300ee](https://github.com/stofu5678/matsu_editor/commit/08300eefc9084ff25d4e8d90c23dea20e408a9b3))
* **grep:** send the plugins the close events when the stdout Grep ends ([#516](https://github.com/stofu5678/matsu_editor/issues/516)) ([e0cf26a](https://github.com/stofu5678/matsu_editor/commit/e0cf26a7e12d2f391f1932e0d6103c66e30de32b))
* **macro:** do not make a macro wait for the print preview ([#515](https://github.com/stofu5678/matsu_editor/issues/515)) ([6cf4ff1](https://github.com/stofu5678/matsu_editor/commit/6cf4ff178069579812f8005c87759b49efde50b2))
* **macro:** run the next call of a key macro after a split command ([#517](https://github.com/stofu5678/matsu_editor/issues/517)) ([8cc0201](https://github.com/stofu5678/matsu_editor/commit/8cc0201e9b778dc3e212fa5bd4bec002658e27bc))
* **view:** move the carets of the other panes with undo and redo ([#518](https://github.com/stofu5678/matsu_editor/issues/518)) ([5e5df27](https://github.com/stofu5678/matsu_editor/commit/5e5df273107cca575269c9fd1796b92a8e8e99ac))

## [0.19.0](https://github.com/stofu5678/matsu_editor/compare/v0.18.0...v0.19.0) (2026-11-18)


### Features

* **grep:** write the Grep result to the standard output with -GOPT=U ([#502](https://github.com/stofu5678/matsu_editor/issues/502)) ([26121a2](https://github.com/stofu5678/matsu_editor/commit/26121a2655f1c7429ee54665922f83c2614ac9d5))
* **plugin:** run plugin handlers in the bundled Lua, MicroPython and mruby ([#499](https://github.com/stofu5678/matsu_editor/issues/499)) ([b1fcc82](https://github.com/stofu5678/matsu_editor/commit/b1fcc826f4cc6d15a540f05318d0af299dc4f769))
* **print:** give macros and plugins the page of the open print preview ([#508](https://github.com/stofu5678/matsu_editor/issues/508)) ([526277b](https://github.com/stofu5678/matsu_editor/commit/526277b268ba5470792bad2ea76555b5574dd567))
* **print:** lay out a big document off the UI thread in the preview ([#509](https://github.com/stofu5678/matsu_editor/issues/509)) ([19fb7a7](https://github.com/stofu5678/matsu_editor/commit/19fb7a75d1e138116e4e5c4e88ce7d92ac5acd07))
* **print:** start the print dialog on the printer the setting remembers ([#507](https://github.com/stofu5678/matsu_editor/issues/507)) ([4b190d5](https://github.com/stofu5678/matsu_editor/commit/4b190d5c6d1c24714a5b80ca3f444803c6114f40))


### Bug Fixes

* **commands:** keep the rows of a box sort in a wrapped view ([#503](https://github.com/stofu5678/matsu_editor/issues/503)) ([a6eb53b](https://github.com/stofu5678/matsu_editor/commit/a6eb53ba2f2f0aa838605a5b908574ee4209776c))
* **grep:** replace in the edited text for a Grep replace with :HWND: ([#504](https://github.com/stofu5678/matsu_editor/issues/504)) ([25b708e](https://github.com/stofu5678/matsu_editor/commit/25b708ecd4e5284ac6c893eb02fda554c1ccc768))
* **view:** free cursor in a drag, and the width of a row as its right edge ([#505](https://github.com/stofu5678/matsu_editor/issues/505)) ([9d373a2](https://github.com/stofu5678/matsu_editor/commit/9d373a26180155c59fc15d3298218f6ac5b7636b))
* **view:** move the carets of the other panes with an edit ([#506](https://github.com/stofu5678/matsu_editor/issues/506)) ([4a66055](https://github.com/stofu5678/matsu_editor/commit/4a66055feaf9366391b1e79ba6d7ef8f48eecf1e))

## [0.18.0](https://github.com/stofu5678/matsu_editor/compare/v0.17.0...v0.18.0) (2026-11-17)


### Features

* **ui:** act on Alt+letter access keys in the main dialogs ([#493](https://github.com/stofu5678/matsu_editor/issues/493)) ([bb46aa6](https://github.com/stofu5678/matsu_editor/commit/bb46aa610809f1656ad814c7ad14d361e4dfa52f))
* **ui:** act on Alt+letter access keys in the remaining dialogs ([#498](https://github.com/stofu5678/matsu_editor/issues/498)) ([f0baa1f](https://github.com/stofu5678/matsu_editor/commit/f0baa1f76a4f7f1754974a8ac5e07b47f7e77c3a))


### Bug Fixes

* **plugin:** deliver a handler's stderr lines before its answer ([#497](https://github.com/stofu5678/matsu_editor/issues/497)) ([f8ab9c5](https://github.com/stofu5678/matsu_editor/commit/f8ab9c5a7dabc0104af1bd5dd7d8fe7432581336))

## [0.17.0](https://github.com/stofu5678/matsu_editor/compare/v0.16.0...v0.17.0) (2026-11-16)


### Features

* **ai:** add the generative AI submenus and move AI one-liners at start (ADR-0035) ([#486](https://github.com/stofu5678/matsu_editor/issues/486)) ([5cd46ea](https://github.com/stofu5678/matsu_editor/commit/5cd46ea70181e8501b9b46eb5843d51970fc37c4))
* **ai:** add the settings page for the AI destinations (ADR-0035) ([#484](https://github.com/stofu5678/matsu_editor/issues/484)) ([8a514e3](https://github.com/stofu5678/matsu_editor/commit/8a514e3aabd0af733073bc2c5ed16aff4e22bf90))
* **ai:** choose the AI functions in the key, toolbar and menu pages (ADR-0035) ([#487](https://github.com/stofu5678/matsu_editor/issues/487)) ([913065a](https://github.com/stofu5678/matsu_editor/commit/913065a552c44fd6961e86cf5ccb3d2ef0527f15))
* **ai:** run an [AI] destination in mode a, with F_AI_PROMPT_n and AiPrompt n ([#480](https://github.com/stofu5678/matsu_editor/issues/480)) ([9f8c07f](https://github.com/stofu5678/matsu_editor/commit/9f8c07fc3cfda5050fa1d966c880244943f3efeb))
* **ai:** send with an instruction in one window, mode b (ADR-0035) ([#489](https://github.com/stofu5678/matsu_editor/issues/489)) ([c7ac4f1](https://github.com/stofu5678/matsu_editor/commit/c7ac4f1f60a01cc26a86af80d924466b031022c7))
* **layout:** lay out proportional fonts by their widths (ADR-0034 stage 4) ([#482](https://github.com/stofu5678/matsu_editor/issues/482)) ([2ca6020](https://github.com/stofu5678/matsu_editor/commit/2ca6020b13157d4da45094e7e1819a7ec2a340d2))
* **ui:** finish proportional fonts in reading, HTML copy and the minimap (ADR-0034 stage 5) ([#488](https://github.com/stofu5678/matsu_editor/issues/488)) ([e7a1120](https://github.com/stofu5678/matsu_editor/commit/e7a112092918cdbe21daa80332146c92acf55e83))

## [0.16.0](https://github.com/stofu5678/matsu_editor/compare/v0.15.0...v0.16.0) (2026-11-16)


### Features

* **config:** add the [AI] settings and the move from [OneLiner] ([#475](https://github.com/stofu5678/matsu_editor/issues/475)) ([da0350f](https://github.com/stofu5678/matsu_editor/commit/da0350f5d62c7b419c3087a9dbb5cab2bfc7e85c))
* **oneliner:** pipe the selection into a PowerShell line that starts with a filter command ([#473](https://github.com/stofu5678/matsu_editor/issues/473)) ([bd482d8](https://github.com/stofu5678/matsu_editor/commit/bd482d8de51fd867350b7d82162957424f502ef0))


### Bug Fixes

* **ui:** size popup menus to their longest item and shorten what the window cannot hold ([#472](https://github.com/stofu5678/matsu_editor/issues/472)) ([e64472a](https://github.com/stofu5678/matsu_editor/commit/e64472a0d5c76d86fc80b32bd4619cecefee50e6))
* **windows:** use the patched GPUI atlas upload as ADR-0004 decided ([#478](https://github.com/stofu5678/matsu_editor/issues/478)) ([2e67d45](https://github.com/stofu5678/matsu_editor/commit/2e67d45004283778ab1cc055d8bc54877729a86d))

## [0.15.0](https://github.com/stofu5678/matsu_editor/compare/v0.14.0...v0.15.0) (2026-11-15)


### Features

* **help:** a Pagefind search page for the help on GitHub Pages ([#462](https://github.com/stofu5678/matsu_editor/issues/462)) ([c2c0f64](https://github.com/stofu5678/matsu_editor/commit/c2c0f645130a734287713ac95e5e5b6a4bbd3e66))
* **help:** open the help on GitHub Pages when none is bundled ([#457](https://github.com/stofu5678/matsu_editor/issues/457)) ([00b5318](https://github.com/stofu5678/matsu_editor/commit/00b5318aec248ede9305ab20b8a72a3949fc60f1))


### Bug Fixes

* **platform:** leave vertical and raster fonts out of the Windows font dialog ([#463](https://github.com/stofu5678/matsu_editor/issues/463)) ([be3f87d](https://github.com/stofu5678/matsu_editor/commit/be3f87d95759295954094c7515a7dcf8bdaed94f))
* **platform:** start the Windows font dialog at the setting's size at any display scale ([#468](https://github.com/stofu5678/matsu_editor/issues/468)) ([c02bb7b](https://github.com/stofu5678/matsu_editor/commit/c02bb7b8b862ef5e14f3eb379bd7cc2616041b86))
* **terminal:** draw the shell tab with a monospaced font when the editor's is not ([#467](https://github.com/stofu5678/matsu_editor/issues/467)) ([7d71c12](https://github.com/stofu5678/matsu_editor/commit/7d71c12b230b1a014e73efbdc4815561dcfc8438))
* **ui:** keep the function key bar on preview, shell and AI log tabs ([#465](https://github.com/stofu5678/matsu_editor/issues/465)) ([b7b02dd](https://github.com/stofu5678/matsu_editor/commit/b7b02ddd5b024426d58fd1965ee11b6807049f63))
* **ui:** run items by their access keys in the outline pane's submenus ([#466](https://github.com/stofu5678/matsu_editor/issues/466)) ([d50acdf](https://github.com/stofu5678/matsu_editor/commit/d50acdf0ec0d137d1330e8755e5ad39c13fa5ee8))

## [0.14.0](https://github.com/stofu5678/matsu_editor/compare/v0.13.0...v0.14.0) (2026-11-15)


### Features

* **ai:** a read-only log tab for what was sent to an AI and its answer (ADR-0030) ([#405](https://github.com/stofu5678/matsu_editor/issues/405)) ([b884ca5](https://github.com/stofu5678/matsu_editor/commit/b884ca54a0aac78973434756ad2fe3f9e6b4b3e1))
* **ai:** ask before sending text to an AI, with a warning for secrets (ADR-0030) ([#406](https://github.com/stofu5678/matsu_editor/issues/406)) ([b12c619](https://github.com/stofu5678/matsu_editor/commit/b12c619a596b8a1efe70ead9b28d1f9bb24e8d0b))
* **ai:** mark a one-liner as sending to a generative AI (ADR-0030) ([#404](https://github.com/stofu5678/matsu_editor/issues/404)) ([1d491d3](https://github.com/stofu5678/matsu_editor/commit/1d491d304d4cb213869ff9928e23c6970f1e6c2d))
* **ai:** send the selection to a generative AI through a marked one-liner (ADR-0030) ([#411](https://github.com/stofu5678/matsu_editor/issues/411)) ([80625a5](https://github.com/stofu5678/matsu_editor/commit/80625a52914d2125e58ecc4f673312b005c32214))
* **help:** lay the ground for the help in docs/help (ADR-0031) ([#401](https://github.com/stofu5678/matsu_editor/issues/401)) ([1ca12d4](https://github.com/stofu5678/matsu_editor/commit/1ca12d487182959c9912d9b5bd6aa4c05386b88c))
* **help:** open the bundled help, search the help, and wire the help buttons ([#434](https://github.com/stofu5678/matsu_editor/issues/434)) ([3a48b32](https://github.com/stofu5678/matsu_editor/commit/3a48b32eb8d7e70de99b5e88b0e48ae1c981220c))
* **oneliner:** keep the one-liners in matsu.ini and number their functions (ADR-0029) ([#395](https://github.com/stofu5678/matsu_editor/issues/395)) ([ba8b2d4](https://github.com/stofu5678/matsu_editor/commit/ba8b2d4b46ac5fdfeef722dffb6e094b621ea5ad))
* **oneliner:** run a one-liner in the shell with the text on stdin (ADR-0029) ([#400](https://github.com/stofu5678/matsu_editor/issues/400)) ([3c87c76](https://github.com/stofu5678/matsu_editor/commit/3c87c7648e85d6c16dbd0f56020e2eba7be8e554))
* **oneliner:** run one-liners from the right-click menu, keys and the input dialog (ADR-0029) ([#403](https://github.com/stofu5678/matsu_editor/issues/403)) ([f86200c](https://github.com/stofu5678/matsu_editor/commit/f86200c8d10ce8e645dac0f58f5375b136829c83))
* **oneliner:** the settings page for the one-liners (ADR-0029) ([#402](https://github.com/stofu5678/matsu_editor/issues/402)) ([bfc5333](https://github.com/stofu5678/matsu_editor/commit/bfc533344e681ed0d3d5351c827ea556ea618668))
* **package:** .deb and .rpm packages for Linux (ADR-0032) ([#397](https://github.com/stofu5678/matsu_editor/issues/397)) ([9c983c9](https://github.com/stofu5678/matsu_editor/commit/9c983c9c111858ebaf3d18a1678ef078d5e2f406))
* **package:** a .dmg for macOS (ADR-0032) ([#396](https://github.com/stofu5678/matsu_editor/issues/396)) ([ab5ce2c](https://github.com/stofu5678/matsu_editor/commit/ab5ce2c05e3b1319e47a6e535522665954546c7a))
* **package:** a Windows installer made with Inno Setup (ADR-0032) ([#398](https://github.com/stofu5678/matsu_editor/issues/398)) ([bbc5edd](https://github.com/stofu5678/matsu_editor/commit/bbc5eddf2ee39f68e79e4342d4854d74154884eb))
* **package:** Homebrew, Scoop and winget files, and the install guide (ADR-0032) ([#413](https://github.com/stofu5678/matsu_editor/issues/413)) ([3ffef38](https://github.com/stofu5678/matsu_editor/commit/3ffef3826974ea0976e477c36a9c08df3dafd90d))
* **plugin:** run .mjs and .ts plugin handlers from the verified source ([#445](https://github.com/stofu5678/matsu_editor/issues/445)) ([df0806d](https://github.com/stofu5678/matsu_editor/commit/df0806d79060706a34f707f596dafd78c7297ed9))
* **plugin:** run plugin handlers in Emacs Lisp and AppleScript ([#450](https://github.com/stofu5678/matsu_editor/issues/450)) ([08b5b9a](https://github.com/stofu5678/matsu_editor/commit/08b5b9a87bc027bed18507251ec97600f7f7d660))
* **plugin:** run plugin handlers in Node.js and Python ([#438](https://github.com/stofu5678/matsu_editor/issues/438)) ([4ae67ef](https://github.com/stofu5678/matsu_editor/commit/4ae67efda5e4b0992de5c74dfbc07b2f17284c57))
* **plugin:** run plugin handlers in PowerShell and Perl ([#448](https://github.com/stofu5678/matsu_editor/issues/448)) ([2aa8d64](https://github.com/stofu5678/matsu_editor/commit/2aa8d64ac3e927cea0e5be75241b186b50e349dc))
* **plugin:** run plugin handlers in Ruby and PHP ([#444](https://github.com/stofu5678/matsu_editor/issues/444)) ([8ae77cb](https://github.com/stofu5678/matsu_editor/commit/8ae77cb8cde52eea74e97e68a974c2b0edb133ff))
* **plugins:** install from a ZIP, show the ReadMe, and BMP icons for plugin commands ([#439](https://github.com/stofu5678/matsu_editor/issues/439)) ([52f623d](https://github.com/stofu5678/matsu_editor/commit/52f623dff0333d29caa2ff142f9e0462b2701d87))
* **ui:** add icons for copy with LF and with CR ([#442](https://github.com/stofu5678/matsu_editor/issues/442)) ([56c8ead](https://github.com/stofu5678/matsu_editor/commit/56c8ead4b3649d360c485ac9b961868d8bf3dd9e))
* **ui:** show a toolbar row on the preview, shell and AI log tabs ([#443](https://github.com/stofu5678/matsu_editor/issues/443)) ([c0e60cd](https://github.com/stofu5678/matsu_editor/commit/c0e60cd1125ef68f9602719eb6c4bb0b283d235e))
* **ui:** take access keys in submenus ([#447](https://github.com/stofu5678/matsu_editor/issues/447)) ([12ea6e9](https://github.com/stofu5678/matsu_editor/commit/12ea6e9ab5af3e150684c1f89954a9026f4bc56f))
* **window:** fill the window list submenu with the open documents ([#433](https://github.com/stofu5678/matsu_editor/issues/433)) ([b4489d9](https://github.com/stofu5678/matsu_editor/commit/b4489d9de15412fecb0af8cc672d8bf6c09fb024))


### Bug Fixes

* **macros:** expand every ExpandParameter symbol in macros and external commands ([#437](https://github.com/stofu5678/matsu_editor/issues/437)) ([d4faa64](https://github.com/stofu5678/matsu_editor/commit/d4faa64164ad82d07a6ead851db759fcbf88ea77))
* **macros:** let scripts pass row counts to the paging functions and a name to FileSaveAsDialog ([#435](https://github.com/stofu5678/matsu_editor/issues/435)) ([9a9e6a5](https://github.com/stofu5678/matsu_editor/commit/9a9e6a58bfe0d578b11ff78db180cdaf751ed237))
* **plugin:** keep a line of output whole across an editor call ([#446](https://github.com/stofu5678/matsu_editor/issues/446)) ([b41944f](https://github.com/stofu5678/matsu_editor/commit/b41944fc836e408211b2f954c74797b8999ecf44))
* **ui:** show a changed plugin's state and the right words for the test run ([#449](https://github.com/stofu5678/matsu_editor/issues/449)) ([d86d604](https://github.com/stofu5678/matsu_editor/commit/d86d6043ad3678e1a8ef56727a1b27d73004e4c4))

## [0.13.0](https://github.com/stofu5678/matsu_editor/compare/v0.12.0...v0.13.0) (2026-11-13)


### Features

* **terminal:** settings for the shell tab and their page (ADR-0028) ([#390](https://github.com/stofu5678/matsu_editor/issues/390)) ([db74e40](https://github.com/stofu5678/matsu_editor/commit/db74e40179f4e7f8c160279a44dee93ae8b1bb55))

## [0.12.0](https://github.com/stofu5678/matsu_editor/compare/v0.11.0...v0.12.0) (2026-11-13)


### Features

* **terminal:** mouse reports, scrollback, links, bell and title in the shell tab (ADR-0028) ([#389](https://github.com/stofu5678/matsu_editor/issues/389)) ([853add7](https://github.com/stofu5678/matsu_editor/commit/853add7ca3725845aee0f9ec384b6e6c0a17bb51))
* **terminal:** open a shell in a tab (ADR-0028) ([#386](https://github.com/stofu5678/matsu_editor/issues/386)) ([0c4c191](https://github.com/stofu5678/matsu_editor/commit/0c4c191167e815c648cc90efd32321078ccbee35))
* **terminal:** type with the IME, paste, select and copy in the shell tab (ADR-0028) ([#388](https://github.com/stofu5678/matsu_editor/issues/388)) ([c118947](https://github.com/stofu5678/matsu_editor/commit/c118947887cba9ed75c0b0e38a84547f0345e893))

## [0.11.0](https://github.com/stofu5678/matsu_editor/compare/v0.10.0...v0.11.0) (2026-11-12)


### Features

* **terminal:** add matsu-terminal, the terminal behind the shell tab (ADR-0028) ([#382](https://github.com/stofu5678/matsu_editor/issues/382)) ([e75703a](https://github.com/stofu5678/matsu_editor/commit/e75703a8bbbe55511537ea8f0fefa4610c3cd573))


### Bug Fixes

* **unsaved:** keep the front tab of the session when an earlier tab's copy goes ([#383](https://github.com/stofu5678/matsu_editor/issues/383)) ([90060e1](https://github.com/stofu5678/matsu_editor/commit/90060e14bd05ab2d2da683fc35452d086d578932))

## [0.10.0](https://github.com/stofu5678/matsu_editor/compare/v0.9.2...v0.10.0) (2026-11-11)


### Features

* **commands:** add URL, HTML and Base64 encoding and decoding of the selection ([#373](https://github.com/stofu5678/matsu_editor/issues/373)) ([8d089b1](https://github.com/stofu5678/matsu_editor/commit/8d089b1fcd97e08f88905c7b46335f00bd939ab0))

## [0.9.2](https://github.com/stofu5678/matsu_editor/compare/v0.9.1...v0.9.2) (2026-11-06)


### Bug Fixes

* **platform:** start programs with the login shell's PATH on macOS when launched from Finder or the Dock ([#364](https://github.com/stofu5678/matsu_editor/issues/364)) ([d352b1f](https://github.com/stofu5678/matsu_editor/commit/d352b1fc31630d1b0aafb78d610f6841b93437b1))

## [0.9.1](https://github.com/stofu5678/matsu_editor/compare/v0.9.0...v0.9.1) (2026-11-06)


### Bug Fixes

* **view:** draw with Menlo and Hiragino Sans on macOS when the text font is not installed ([#362](https://github.com/stofu5678/matsu_editor/issues/362)) ([e0216c7](https://github.com/stofu5678/matsu_editor/commit/e0216c7fb4bc35b4cc718f6967145eb7100c281f))

## [0.9.0](https://github.com/stofu5678/matsu_editor/compare/v0.8.0...v0.9.0) (2026-11-05)


### Features

* **diagnostics:** print how the text font is chosen when MATSU_FONT_DIAGNOSTICS is set ([#358](https://github.com/stofu5678/matsu_editor/issues/358)) ([2627717](https://github.com/stofu5678/matsu_editor/commit/2627717e5f53b9940e785e16ca73b494800370dd))
* **file:** keep the undo history across saves of huge files and check the free space (ADR-0020) ([#353](https://github.com/stofu5678/matsu_editor/issues/353)) ([b0a8de0](https://github.com/stofu5678/matsu_editor/commit/b0a8de005be69886522f21e5253d202217b87bbc))


### Bug Fixes

* **packaging:** give the macOS app a full rounded-square icon ([#352](https://github.com/stofu5678/matsu_editor/issues/352)) ([9fbb026](https://github.com/stofu5678/matsu_editor/commit/9fbb026e16a27c295721caeb92fc1c9845dc6f89))
* **view:** draw each character in its own column when the font's widths do not match ([#354](https://github.com/stofu5678/matsu_editor/issues/354)) ([76a2c0d](https://github.com/stofu5678/matsu_editor/commit/76a2c0dc51553d738f9bf13964b90b2075aae9d2))
* **view:** split the pieces placed one by one at grapheme boundaries with unicode-segmentation ([#361](https://github.com/stofu5678/matsu_editor/issues/361)) ([b179b62](https://github.com/stofu5678/matsu_editor/commit/b179b629579db35a3765ba37be81370ffa73b4fc))

## [0.8.0](https://github.com/stofu5678/matsu_editor/compare/v0.7.0...v0.8.0) (2026-11-04)


### Features

* **grep:** read huge files by ranges in grep, diff and macros (ADR-0020) ([#334](https://github.com/stofu5678/matsu_editor/issues/334)) ([d56a851](https://github.com/stofu5678/matsu_editor/commit/d56a851a70af48c7dc69c70b8293e5d7a0bc9c5e))
* **outline:** remember the floating outline, dock it by dragging the title, and expand all ([#351](https://github.com/stofu5678/matsu_editor/issues/351)) ([377d01b](https://github.com/stofu5678/matsu_editor/commit/377d01b000e839eb28a8b3379efa585b24707408))
* **plugins:** run the complement jacks of plugins (ADR-0026) ([#333](https://github.com/stofu5678/matsu_editor/issues/333)) ([ceb2f4c](https://github.com/stofu5678/matsu_editor/commit/ceb2f4c6d045b2824b397721206278682f34a4fb))
* **plugins:** run the outline jack of plugins (ADR-0026) ([#335](https://github.com/stofu5678/matsu_editor/issues/335)) ([5267cac](https://github.com/stofu5678/matsu_editor/commit/5267cacbfb2711eb76cdeadbdacaa7ae500a288c))
* **plugins:** run the smart indent jack of plugins (ADR-0026) ([#338](https://github.com/stofu5678/matsu_editor/issues/338)) ([406b0a2](https://github.com/stofu5678/matsu_editor/commit/406b0a29aae1122bbd869179c84f0284668faa01))
* **print:** fill the page numbers in the preview, underline tabs in color, and print in TSV mode ([#340](https://github.com/stofu5678/matsu_editor/issues/340)) ([cc6674a](https://github.com/stofu5678/matsu_editor/commit/cc6674af387480a205b282c71a984e9cdc054a9c))
* **settings:** keep the Grep, DIFF, tag and dialog position choices ([#344](https://github.com/stofu5678/matsu_editor/issues/344)) ([3b0b3bc](https://github.com/stofu5678/matsu_editor/commit/3b0b3bc504e465a2cabf959226850b6b5014136b))
* **types:** check that the regex keywords compile and cap the imported list area ([#341](https://github.com/stofu5678/matsu_editor/issues/341)) ([c278853](https://github.com/stofu5678/matsu_editor/commit/c2788535492c3d2997ede4fe840a3a0d5a59aad7))
* **types:** use the line number, code page, IME and icon options of the window page ([#336](https://github.com/stofu5678/matsu_editor/issues/336)) ([595e29a](https://github.com/stofu5678/matsu_editor/commit/595e29a5955b7a56411781c1dafcbb63a99cb8f5))
* **view:** draw the background image of the type settings ([#346](https://github.com/stofu5678/matsu_editor/issues/346)) ([7450f47](https://github.com/stofu5678/matsu_editor/commit/7450f473a24e6fcd68599e190d8bdb401dc2dd1b))
* **view:** move to the parts of a huge file that the scan has not reached (ADR-0020) ([#339](https://github.com/stofu5678/matsu_editor/issues/339)) ([c713c64](https://github.com/stofu5678/matsu_editor/commit/c713c6461d1d018492ae3048cb71b3a9e23582fb))
* **view:** repeat the scroll bar arrows and track while pressed and add the vertical arrows and the split box ([#350](https://github.com/stofu5678/matsu_editor/issues/350)) ([f893ee7](https://github.com/stofu5678/matsu_editor/commit/f893ee750b73fbf9421d4ec3a7c4c7fbe7c92541))


### Bug Fixes

* **deps:** replace the yanked async-executor 1.14.0 with 1.14.1 ([#345](https://github.com/stofu5678/matsu_editor/issues/345)) ([97a3dc2](https://github.com/stofu5678/matsu_editor/commit/97a3dc22316a82a0ba202a01d58dc397d2ce1662))
* **plugins:** send the close events from every way of closing (ADR-0026) ([#337](https://github.com/stofu5678/matsu_editor/issues/337)) ([f273926](https://github.com/stofu5678/matsu_editor/commit/f27392624c2789ec230a4f088f660c30110e4a77))
* **ui:** give the dialogs opened from the menus the keyboard focus ([#347](https://github.com/stofu5678/matsu_editor/issues/347)) ([72fe3c9](https://github.com/stofu5678/matsu_editor/commit/72fe3c9ae63fa9de88e1005e7764c572c409fd7e))
* **view:** show the NW11 and NW12 errors, draw the lines below the end, and keep the detected indent in the document ([#342](https://github.com/stofu5678/matsu_editor/issues/342)) ([ac12c8a](https://github.com/stofu5678/matsu_editor/commit/ac12c8a87b655a13a3da1c94c7776a87c697f0ef))

## [0.7.0](https://github.com/stofu5678/matsu_editor/compare/v0.6.0...v0.7.0) (2026-11-02)


### Features

* **commands:** handle box selections in trim, indent and word delete like Sakura ([#308](https://github.com/stofu5678/matsu_editor/issues/308)) ([755fee0](https://github.com/stofu5678/matsu_editor/commit/755fee0169ea23208baa5170951632d3fff27a8a))
* **grep:** search the text being edited and keep the histories of the Grep boxes ([#323](https://github.com/stofu5678/matsu_editor/issues/323)) ([9153724](https://github.com/stofu5678/matsu_editor/commit/91537242b25fa6d114fd024074434c7d5a8162ec))
* **layout:** add kinsoku, wrapped-line indent and the tab marks of the type screen ([#307](https://github.com/stofu5678/matsu_editor/issues/307)) ([16b4028](https://github.com/stofu5678/matsu_editor/commit/16b402848e80d7926911bc8e7ba73c2b3f5e9eae))
* **menu:** run popup menu items by their access keys ([#319](https://github.com/stofu5678/matsu_editor/issues/319)) ([58de78a](https://github.com/stofu5678/matsu_editor/commit/58de78a1075f76f7cd98ca7e42e709221a9184fc))
* **outline:** dock the outline on any side and keep its place and width ([#314](https://github.com/stofu5678/matsu_editor/issues/314)) ([73f9d88](https://github.com/stofu5678/matsu_editor/commit/73f9d889cf12c3cbda71821c6e4a16d4b9a5ebd1))
* **plugins:** edit plugin options in a dialog (ADR-0026) ([#309](https://github.com/stofu5678/matsu_editor/issues/309)) ([1a05119](https://github.com/stofu5678/matsu_editor/commit/1a051199075a030f354b9e779d6fab315002dd53))
* **plugins:** run plugin commands from menus, keys and toolbars (ADR-0026) ([#311](https://github.com/stofu5678/matsu_editor/issues/311)) ([6696945](https://github.com/stofu5678/matsu_editor/commit/6696945119ced7e027e3492713c8bf4391cd0c33))
* **plugins:** run the event jacks of plugins (ADR-0026) ([#320](https://github.com/stofu5678/matsu_editor/issues/320)) ([5fe1356](https://github.com/stofu5678/matsu_editor/commit/5fe13568f20e776f38fa144faee21e93c08bbe88))
* **print:** print in color and fill the rest of the header variables ([#322](https://github.com/stofu5678/matsu_editor/issues/322)) ([0a41dc4](https://github.com/stofu5678/matsu_editor/commit/0a41dc4b79f8353a6e011d4fb517895b7e9ed7b2))
* **settings:** add the window size dialog and make the small common options work ([#315](https://github.com/stofu5678/matsu_editor/issues/315)) ([52dbed3](https://github.com/stofu5678/matsu_editor/commit/52dbed32322ad4c640689d92addc5bd54c525de8))
* **settings:** make the indent and input options of the type screen work ([#310](https://github.com/stofu5678/matsu_editor/issues/310)) ([742b0b7](https://github.com/stofu5678/matsu_editor/commit/742b0b7773879c1d42fc9b45c33ad54c557f43c8))
* **settings:** unify colors and choose keyword sets 2 to 10 in the type colors ([#313](https://github.com/stofu5678/matsu_editor/issues/313)) ([7593a11](https://github.com/stofu5678/matsu_editor/commit/7593a1115cc919e408f641e60e83d77376443ada))
* **types:** use the C/C++ indent options and detect the indentation on load ([#321](https://github.com/stofu5678/matsu_editor/issues/321)) ([ac2327e](https://github.com/stofu5678/matsu_editor/commit/ac2327e94a9d7cc1fbb7d061fe64d8691c0c9e5d))
* **view:** add the horizontal scroll bar ([#324](https://github.com/stofu5678/matsu_editor/issues/324)) ([67fa83e](https://github.com/stofu5678/matsu_editor/commit/67fa83e2290ea8ad64691eb5d00b7422ba0573d4))
* **view:** draw the wrap column line, line number separators and search colors in the HTML copy ([#318](https://github.com/stofu5678/matsu_editor/issues/318)) ([4c37612](https://github.com/stofu5678/matsu_editor/commit/4c376126442abf71388cbe4d201a6b4692cdd173))
* **view:** use the column and line spacing and the TSV and CSV modes ([#325](https://github.com/stofu5678/matsu_editor/issues/325)) ([77224c7](https://github.com/stofu5678/matsu_editor/commit/77224c7f8e70672b19caeffc29137b959b08e559))

## [0.6.0](https://github.com/stofu5678/matsu_editor/compare/v0.5.2...v0.6.0) (2026-11-01)


### Features

* **database:** name the commands after the database and choose a connection to run ([#297](https://github.com/stofu5678/matsu_editor/issues/297)) ([5295020](https://github.com/stofu5678/matsu_editor/commit/5295020960e50892dbf7f3e905d35c9a463a5ecb))
* **file-dialog:** list every document type in the save dialog ([#294](https://github.com/stofu5678/matsu_editor/issues/294)) ([813da82](https://github.com/stofu5678/matsu_editor/commit/813da82c21237ec9898b16646582c4ee7aacd3c1))
* **macros:** list the file types of every macro language in the open dialogs ([#293](https://github.com/stofu5678/matsu_editor/issues/293)) ([9ef6859](https://github.com/stofu5678/matsu_editor/commit/9ef68596d75412dbae9d3e6a62341a9a9d35c184))
* **menu:** open the menus with their access keys on Windows and Linux ([#303](https://github.com/stofu5678/matsu_editor/issues/303)) ([2077c47](https://github.com/stofu5678/matsu_editor/commit/2077c472f66456b74c670a9385111ba946098e30))


### Bug Fixes

* **settings:** add MATSU's own menu items to menus saved before them ([#295](https://github.com/stofu5678/matsu_editor/issues/295)) ([f2fd99b](https://github.com/stofu5678/matsu_editor/commit/f2fd99bcb327c3cafdd1c7a19f142443d9cb15d4))
* **settings:** keep the menu commands MATSU cannot name when the menus are saved ([#305](https://github.com/stofu5678/matsu_editor/issues/305)) ([61adef6](https://github.com/stofu5678/matsu_editor/commit/61adef621f2217f709643a95bb82a7b0d7ba966b))

## [0.5.2](https://github.com/stofu5678/matsu_editor/compare/v0.5.1...v0.5.2) (2026-10-31)


### Bug Fixes

* **database:** read client output as UTF-8 or Shift_JIS line by line by default ([#289](https://github.com/stofu5678/matsu_editor/issues/289)) ([d7b98b6](https://github.com/stofu5678/matsu_editor/commit/d7b98b6c9eb35b7f1c28ba3768574d28efed4597))
* **macros:** keep macros and plugins apart across the panes of a document ([#291](https://github.com/stofu5678/matsu_editor/issues/291)) ([cbbd430](https://github.com/stofu5678/matsu_editor/commit/cbbd430ad2a4d43f73f86ef9ab41318e14a2969e))

## [0.5.1](https://github.com/stofu5678/matsu_editor/compare/v0.5.0...v0.5.1) (2026-10-30)


### Bug Fixes

* **platform:** give the Windows confirmation boxes the title of the application ([#269](https://github.com/stofu5678/matsu_editor/issues/269)) ([2b3eb87](https://github.com/stofu5678/matsu_editor/commit/2b3eb873ab239764d985528e30b2caeddca25f52))
* **ui:** show the OK boxes on Windows and let Esc and the close button cancel them ([#287](https://github.com/stofu5678/matsu_editor/issues/287)) ([5106873](https://github.com/stofu5678/matsu_editor/commit/51068737d5f787a0dbfc65464f8725dacfdc08bb))

## [0.5.0](https://github.com/stofu5678/matsu_editor/compare/v0.4.0...v0.5.0) (2026-10-29)


### Features

* **plugins:** ask before a plugin is enabled and stop changed ones (ADR-0026) ([#279](https://github.com/stofu5678/matsu_editor/issues/279)) ([2e35f27](https://github.com/stofu5678/matsu_editor/commit/2e35f27f993c83f3379ea40429a05ac71392bb19))
* **plugins:** run plugins in a resident host (ADR-0026) ([#282](https://github.com/stofu5678/matsu_editor/issues/282)) ([58a9842](https://github.com/stofu5678/matsu_editor/commit/58a9842e443b227030f18fd202b92b0e33e8c18c))
* **tabs:** add Sakura's multi-row tabs, the tab position, icons and widths ([#280](https://github.com/stofu5678/matsu_editor/issues/280)) ([6cde271](https://github.com/stofu5678/matsu_editor/commit/6cde2711186efbaa76c462a673177338dca27d33))
* **ui:** run launch positions and macro moves after the scan of a huge file (ADR-0020) ([#281](https://github.com/stofu5678/matsu_editor/issues/281)) ([b27993d](https://github.com/stofu5678/matsu_editor/commit/b27993d656349d2d5f3cc1d76faddaa2812a739d))
* **view:** limit layout, coloring and outline on huge files (ADR-0020) ([#283](https://github.com/stofu5678/matsu_editor/issues/283)) ([d9ed4e6](https://github.com/stofu5678/matsu_editor/commit/d9ed4e64299fab50dcee74e58743c01943c3d14b))

## [0.4.0](https://github.com/stofu5678/matsu_editor/compare/v0.3.0...v0.4.0) (2026-10-25)


### Features

* **core:** add the block line index and the background scan (ADR-0020) ([#259](https://github.com/stofu5678/matsu_editor/issues/259)) ([3dcee4f](https://github.com/stofu5678/matsu_editor/commit/3dcee4f51e6cd629711f734e1e4e5d4e7d7d9432))
* **macros:** finish GetLineAttribute, the page commands' counts, nested undo and BOM-less .mac ([#274](https://github.com/stofu5678/matsu_editor/issues/274)) ([34dffa7](https://github.com/stofu5678/matsu_editor/commit/34dffa74714146b08da7403ff992973ff94714d1))
* **macros:** run AppleScript macros on macOS (ADR-0025) ([#270](https://github.com/stofu5678/matsu_editor/issues/270)) ([9f3ec15](https://github.com/stofu5678/matsu_editor/commit/9f3ec159e6c563808c56757574ad479ee2a6ee61))
* **outline:** port the PL/SQL, COBOL and assembler analyzers ([#257](https://github.com/stofu5678/matsu_editor/issues/257)) ([0db95bc](https://github.com/stofu5678/matsu_editor/commit/0db95bc2526c69d7e63935708839bdbe89b771d3))
* **outline:** port the TeX, Erlang and rule file analyzers ([#272](https://github.com/stofu5678/matsu_editor/issues/272)) ([e45d7dc](https://github.com/stofu5678/matsu_editor/commit/e45d7dcd823651fd40ff7e8099833759c39ebfff))
* **plugins:** read plugin.def and show the plugins in the settings (ADR-0026) ([#275](https://github.com/stofu5678/matsu_editor/issues/275)) ([27154b1](https://github.com/stofu5678/matsu_editor/commit/27154b1132d56c79e01d7b1dd4e0ef8e613e8e21))
* **settings:** add, delete, copy and move types, and import and export them ([#271](https://github.com/stofu5678/matsu_editor/issues/271)) ([1f327f4](https://github.com/stofu5678/matsu_editor/commit/1f327f43880dbe3184a055ade887b54cce8f45af))
* **ui:** open huge files by ranges with a background scan (ADR-0020) ([#276](https://github.com/stofu5678/matsu_editor/issues/276)) ([e733a41](https://github.com/stofu5678/matsu_editor/commit/e733a416db169245b088bcc32e69279bab8a1f21))
* **ui:** quit without the save question when the copies are kept (ADR-0022) ([#258](https://github.com/stofu5678/matsu_editor/issues/258)) ([b1ce144](https://github.com/stofu5678/matsu_editor/commit/b1ce144373b2fd939586e3273bc7ad7ee9f2b2ae))
* **view:** add Sakura's free cursor and the caret shapes ([#277](https://github.com/stofu5678/matsu_editor/issues/277)) ([1853219](https://github.com/stofu5678/matsu_editor/commit/1853219f3a3a64d4ab43304ff2bb8089c0388f8f))
* **view:** expose the editor text to screen readers ([#260](https://github.com/stofu5678/matsu_editor/issues/260)) ([0838872](https://github.com/stofu5678/matsu_editor/commit/08388723aba137b171234aa7ec28d769d70bb281))


### Bug Fixes

* **commands:** security review of the database functions (ADR-0023) ([#273](https://github.com/stofu5678/matsu_editor/issues/273)) ([909a6f3](https://github.com/stofu5678/matsu_editor/commit/909a6f39ef4192d729517161d87b4e4ee983ee11))

## [0.3.0](https://github.com/stofu5678/matsu_editor/compare/v0.2.0...v0.3.0) (2026-10-25)


### Features

* add the last Sakura functions and expose the status bar message ([#232](https://github.com/stofu5678/matsu_editor/issues/232)) ([4e7b3f4](https://github.com/stofu5678/matsu_editor/commit/4e7b3f40439ded74fa54f4a7f542145a5d6d45b7))
* **commands:** jump from a database client's error line to the SQL (ADR-0023) ([#249](https://github.com/stofu5678/matsu_editor/issues/249)) ([1b068d7](https://github.com/stofu5678/matsu_editor/commit/1b068d75aa717f74e1e4bcdda4d4e337220c6951))
* **commands:** run SQL on the default database connection (ADR-0023) ([#237](https://github.com/stofu5678/matsu_editor/issues/237)) ([93f89bc](https://github.com/stofu5678/matsu_editor/commit/93f89bc71bbf52a48ae9b0ddce34fbb7d117d606))
* **config:** add the SQL type and keyword set for coloring (ADR-0023) ([#252](https://github.com/stofu5678/matsu_editor/issues/252)) ([c0abbd2](https://github.com/stofu5678/matsu_editor/commit/c0abbd2991663b2a7883977dd57a21460ce023e5))
* **config:** add the store for unsaved documents (ADR-0022) ([#233](https://github.com/stofu5678/matsu_editor/issues/233)) ([49d18f0](https://github.com/stofu5678/matsu_editor/commit/49d18f0bfc395ca36c08653f9f34042617430d42))
* **macos:** show Sakura's icons in the native menu bar (ADR-0024) ([#234](https://github.com/stofu5678/matsu_editor/issues/234)) ([741c1ba](https://github.com/stofu5678/matsu_editor/commit/741c1baee1791b2ca9c463237d8dc77572c40cd7))
* **macros:** add Sleep, SetDrawSwitch and message boxes to key macros ([#248](https://github.com/stofu5678/matsu_editor/issues/248)) ([d6b1458](https://github.com/stofu5678/matsu_editor/commit/d6b1458cc8bddc94b1e39016814e44bed4b74753))
* **macros:** run Emacs Lisp macros (ADR-0025) ([#247](https://github.com/stofu5678/matsu_editor/issues/247)) ([fe1cf1f](https://github.com/stofu5678/matsu_editor/commit/fe1cf1f0e5d3e990ed6c56ddfbc82a16037715ac))
* **macros:** run Perl macros (ADR-0025) ([#245](https://github.com/stofu5678/matsu_editor/issues/245)) ([7d83bc3](https://github.com/stofu5678/matsu_editor/commit/7d83bc3fdf4dcfee7fc3a29188028a4794023052))
* **macros:** run PowerShell macros (ADR-0025) ([#244](https://github.com/stofu5678/matsu_editor/issues/244)) ([aefd4e4](https://github.com/stofu5678/matsu_editor/commit/aefd4e4260f6dd3cce4b7c37efdbe2d375eda038))
* **macros:** run TypeScript macros with Node.js (ADR-0025) ([#235](https://github.com/stofu5678/matsu_editor/issues/235)) ([4343e6a](https://github.com/stofu5678/matsu_editor/commit/4343e6af20c6f515ec528bd0ad460723986284a9))
* **plugin:** add sample macros that run SQL on a database (ADR-0023) ([#254](https://github.com/stofu5678/matsu_editor/issues/254)) ([6acade1](https://github.com/stofu5678/matsu_editor/commit/6acade15f02a1bdc9ca9ba6d44e625561d8384e6))
* **settings:** keep the search options and the window size and position ([#251](https://github.com/stofu5678/matsu_editor/issues/251)) ([32cec49](https://github.com/stofu5678/matsu_editor/commit/32cec491bf5689828830b1b2b871f823effbb2ce))
* **settings:** make the edit, general and window settings work ([#239](https://github.com/stofu5678/matsu_editor/issues/239)) ([93abbf1](https://github.com/stofu5678/matsu_editor/commit/93abbf14bf0eaae6293f0e9512ff7e4eb1585381))
* **ui:** add the preview tab for Markdown and HTML (ADR-0024) ([#253](https://github.com/stofu5678/matsu_editor/issues/253)) ([3736d42](https://github.com/stofu5678/matsu_editor/commit/3736d4219ea564ab22a6d897620af3a4fc9f50d5))
* **ui:** bring the kept documents back at the start (ADR-0022) ([#255](https://github.com/stofu5678/matsu_editor/issues/255)) ([c38fba8](https://github.com/stofu5678/matsu_editor/commit/c38fba87daa65040f5ceda221667035ece9fa4fe))
* **ui:** keep unsaved documents in the background (ADR-0022) ([#241](https://github.com/stofu5678/matsu_editor/issues/241)) ([154ba97](https://github.com/stofu5678/matsu_editor/commit/154ba97c74bd2a437a323221ac9c513b3847eb83))
* **ui:** show the menus of the kind of the active tab (ADR-0024) ([#243](https://github.com/stofu5678/matsu_editor/issues/243)) ([22bf0f9](https://github.com/stofu5678/matsu_editor/commit/22bf0f98bc37a7c61a2b6f661297f259ac537bf8))
* **view:** add Sakura's mouse operations ([#236](https://github.com/stofu5678/matsu_editor/issues/236)) ([550916f](https://github.com/stofu5678/matsu_editor/commit/550916f13c0a3252812ce97946582073d7969829))


### Bug Fixes

* **view:** forget the held mouse buttons when the window loses the activation ([#246](https://github.com/stofu5678/matsu_editor/issues/246)) ([f0b662c](https://github.com/stofu5678/matsu_editor/commit/f0b662ccc48c22a5ed81587954b04fa854712ce8))

## [0.2.0](https://github.com/stofu5678/matsu_editor/compare/v0.1.0...v0.2.0) (2026-10-23)


### ⚠ BREAKING CHANGES

* rename UME Editor to MATSU Editor (ADR-0021) ([#225](https://github.com/stofu5678/matsu_editor/issues/225))

### Features

* rename UME Editor to MATSU Editor (ADR-0021) ([#225](https://github.com/stofu5678/matsu_editor/issues/225)) ([51430d7](https://github.com/stofu5678/matsu_editor/commit/51430d7c0cb9223cf0b2bfffeccde296e9a4caf7))

## 0.1.0 (2026-10-22)


### Features

* accept Sakura's command-line options ([#127](https://github.com/stofu5678/ume_editor/issues/127)) ([05a00e7](https://github.com/stofu5678/ume_editor/commit/05a00e72a4ac43a39b90061a6997116772029a35))
* add the UME Editor icon ([#198](https://github.com/stofu5678/ume_editor/issues/198)) ([975289a](https://github.com/stofu5678/ume_editor/commit/975289a8a208553f76df188e1b6318c25902ff07))
* **commands:** add copy with LF and copy with CR line endings ([#219](https://github.com/stofu5678/ume_editor/issues/219)) ([37cba89](https://github.com/stofu5678/ume_editor/commit/37cba8931c5fcc5bd0d20908e9c761a148522aba))
* **commands:** add Sakura's bookmarks ([#74](https://github.com/stofu5678/ume_editor/issues/74)) ([fbf1076](https://github.com/stofu5678/ume_editor/commit/fbf1076cfb62631399c0743a2058616b254e29da))
* **commands:** add Sakura's box selection moves ([#71](https://github.com/stofu5678/ume_editor/issues/71)) ([71cf098](https://github.com/stofu5678/ume_editor/commit/71cf098060680eaa1653cef6b6060bdf77f8fb7c))
* **commands:** add Sakura's character code conversions, Base64 and uudecode ([#70](https://github.com/stofu5678/ume_editor/issues/70)) ([f0b6d8d](https://github.com/stofu5678/ume_editor/commit/f0b6d8d786d13894a6f663e6660128e793155540))
* **commands:** add Sakura's jump history, paragraph moves and wheel functions ([#68](https://github.com/stofu5678/ume_editor/issues/68)) ([b66eb46](https://github.com/stofu5678/ume_editor/commit/b66eb46331fcf54f60745619f91e6b783ac032ca))
* **commands:** add Sakura's line, indent, trim and sort commands ([#42](https://github.com/stofu5678/ume_editor/issues/42)) ([7ae2ebf](https://github.com/stofu5678/ume_editor/commit/7ae2ebf45496b74a14a57bc32b6f67673e2e5cc7))
* **commands:** add Sakura's macro-only commands ([#97](https://github.com/stofu5678/ume_editor/issues/97)) ([f82e8c4](https://github.com/stofu5678/ume_editor/commit/f82e8c493efee4445b5b071858a2e311d6f3c674))
* **commands:** add Sakura's selection lock, input line endings and modified lines ([#84](https://github.com/stofu5678/ume_editor/issues/84)) ([c579af1](https://github.com/stofu5678/ume_editor/commit/c579af10f52c0722932321b4aeb729a1c12768db))
* **commands:** add the command trait, CommandContext and undo ([#33](https://github.com/stofu5678/ume_editor/issues/33)) ([b03ab67](https://github.com/stofu5678/ume_editor/commit/b03ab67ff54ee51eae89822799c9dffb6d3c513c))
* **commands:** convert case, width and tabs like Sakura ([#43](https://github.com/stofu5678/ume_editor/issues/43)) ([aa4d0f9](https://github.com/stofu5678/ume_editor/commit/aa4d0f9a56235e67ec2cdbcf9a15e893de1c558c))
* **commands:** copy the selection as colored HTML and copy the key list ([#170](https://github.com/stofu5678/ume_editor/issues/170)) ([af0743f](https://github.com/stofu5678/ume_editor/commit/af0743fb032c91e0be727d881391482a9a4b16f3))
* **commands:** cut, copy and paste with Sakura's rules ([#45](https://github.com/stofu5678/ume_editor/issues/45)) ([3764c0a](https://github.com/stofu5678/ume_editor/commit/3764c0a58d54a4ba82b465336e93c80fab2709cc))
* **commands:** edit, cut, copy and paste box selections ([#83](https://github.com/stofu5678/ume_editor/issues/83)) ([2811e3d](https://github.com/stofu5678/ume_editor/commit/2811e3d6bd60498a360a39bda7a0a5455b3153e0))
* **commands:** generate Sakura's command, key and menu tables ([#27](https://github.com/stofu5678/ume_editor/issues/27)) ([3a2fe63](https://github.com/stofu5678/ume_editor/commit/3a2fe63e60316a94d16a3c7084a5184afc473219))
* **commands:** insert spaces for Tab when the type says so ([#166](https://github.com/stofu5678/ume_editor/issues/166)) ([5ce853e](https://github.com/stofu5678/ume_editor/commit/5ce853efe6bbe13ede53c69e0b5da7672c93c898))
* **commands:** map keys to commands with Sakura's defaults ([#35](https://github.com/stofu5678/ume_editor/issues/35)) ([e4f70e7](https://github.com/stofu5678/ume_editor/commit/e4f70e777dab0db6ac8acd61949b1ada39430137))
* **commands:** move and select by words like Sakura ([#41](https://github.com/stofu5678/ume_editor/issues/41)) ([3400608](https://github.com/stofu5678/ume_editor/commit/3400608179020c985a9ae8db4bb2117039125e01))
* **commands:** switch between insert and overwrite mode like Sakura ([#51](https://github.com/stofu5678/ume_editor/issues/51)) ([349d876](https://github.com/stofu5678/ume_editor/commit/349d8765830054dc668aaf40861364bb5dc8a50b))
* **commands:** take the tab width from the layout ([#60](https://github.com/stofu5678/ume_editor/issues/60)) ([0963b56](https://github.com/stofu5678/ume_editor/commit/0963b56fedb377fae89ffa4349d5499df5a4463d))
* **config:** add copy with LF and CR to the default right-click menu ([#222](https://github.com/stofu5678/ume_editor/issues/222)) ([c31c037](https://github.com/stofu5678/ume_editor/commit/c31c037de246b3bd1f39dacb347a4cfc62a4fa28))
* **config:** add document types for JavaScript, Rust and other languages ([#113](https://github.com/stofu5678/ume_editor/issues/113)) ([80f5cea](https://github.com/stofu5678/ume_editor/commit/80f5ceaebdb9357b0349b16f8ea45adc5352904f))
* **config:** add Sakura's document types ([#96](https://github.com/stofu5678/ume_editor/issues/96)) ([bf63b27](https://github.com/stofu5678/ume_editor/commit/bf63b2707bb9f56c301029ff47036b9687c240c7))
* **config:** follow each language's indentation and add file names for the extra types ([#120](https://github.com/stofu5678/ume_editor/issues/120)) ([46257d6](https://github.com/stofu5678/ume_editor/commit/46257d65e61f0bf95d8efb8bf8ff281aabc547c8))
* **config:** read and write ume.ini in Sakura's settings format ([#31](https://github.com/stofu5678/ume_editor/issues/31)) ([c18178e](https://github.com/stofu5678/ume_editor/commit/c18178e042207bedfdeaedcef5d065bfdf95f954))
* **core:** add the piece tree text buffer ([#28](https://github.com/stofu5678/ume_editor/issues/28)) ([3414ec4](https://github.com/stofu5678/ume_editor/commit/3414ec49ad896c469e78c704318004266deeafe6))
* **core:** choose what a save keeps of the file it replaces ([#56](https://github.com/stofu5678/ume_editor/issues/56)) ([5252a4d](https://github.com/stofu5678/ume_editor/commit/5252a4d55a10a10ac4b68d5001071d36ec6655ce))
* **core:** detect and convert Sakura's encodings ([#29](https://github.com/stofu5678/ume_editor/issues/29)) ([47173fd](https://github.com/stofu5678/ume_editor/commit/47173fd8f7a8b2cdeab2e8e4b18d4f74f08be530))
* **core:** open and save files in their own encoding ([#37](https://github.com/stofu5678/ume_editor/issues/37)) ([636fe37](https://github.com/stofu5678/ume_editor/commit/636fe37488160e944dc874fee1929e1189a019d7))
* **core:** open files of any size ([#57](https://github.com/stofu5678/ume_editor/issues/57)) ([f3cd480](https://github.com/stofu5678/ume_editor/commit/f3cd480e1b5a27a946a5ba469f1b5e5b3ecd5778))
* **core:** read a file by ranges through a cache (ADR-0020) ([#216](https://github.com/stofu5678/ume_editor/issues/216)) ([4ab60ae](https://github.com/stofu5678/ume_editor/commit/4ab60ae1247edf15fd13367987e3af94ea918c06))
* **core:** read and write Windows code pages such as GBK, Big5 and EUC-KR ([#53](https://github.com/stofu5678/ume_editor/issues/53)) ([d5615d2](https://github.com/stofu5678/ume_editor/commit/d5615d29bc352f1f275b6da8da7459bedfd34a20))
* **core:** search the document like Sakura ([#34](https://github.com/stofu5678/ume_editor/issues/34)) ([a8a6e8a](https://github.com/stofu5678/ume_editor/commit/a8a6e8af237ac346f9c970f84a1f5cd781403888))
* **core:** treat NEL, LS and PS as line endings only when the setting says so ([#176](https://github.com/stofu5678/ume_editor/issues/176)) ([6d6668c](https://github.com/stofu5678/ume_editor/commit/6d6668c3efe69f9118cdfa13a4bee5218a78bdee))
* **encoding:** add UTF-32, save with '?' from FileSaveAs, follow cp950 ([#210](https://github.com/stofu5678/ume_editor/issues/210)) ([e56d615](https://github.com/stofu5678/ume_editor/commit/e56d61526594464a06a0b35cc3809e10cf77c663))
* give new documents the line ending of the OS ([#55](https://github.com/stofu5678/ume_editor/issues/55)) ([ee1b054](https://github.com/stofu5678/ume_editor/commit/ee1b0547469e81fab6a60bb4417776b1cde396cd))
* hand a second launch over to the running UME Editor ([#108](https://github.com/stofu5678/ume_editor/issues/108)) ([fa2cbbd](https://github.com/stofu5678/ume_editor/commit/fa2cbbd7935b9bbfad35bd140474b660feb77cdf))
* **layout:** lay out the whole document and update it on edits ([#36](https://github.com/stofu5678/ume_editor/issues/36)) ([29e253d](https://github.com/stofu5678/ume_editor/commit/29e253d984112adf69a5d36a7fc06d969c14738e))
* **layout:** wrap lines and map columns like Sakura ([#26](https://github.com/stofu5678/ume_editor/issues/26)) ([e4e4707](https://github.com/stofu5678/ume_editor/commit/e4e4707d68707c9a47747ecaa69ec2058a7ab157))
* **macro:** add InputBox, CreateMenu and ChangeInsertSpace ([#155](https://github.com/stofu5678/ume_editor/issues/155)) ([807dff3](https://github.com/stofu5678/ume_editor/commit/807dff3fc1fea9e9beb3ce566abf68e804a36101))
* **macros:** keep the recorded key macro in RecKey.mac and add InsText ([#178](https://github.com/stofu5678/ume_editor/issues/178)) ([b56a161](https://github.com/stofu5678/ume_editor/commit/b56a161714f5a8b40e3ae4c37e11168c6ae39200))
* **package:** ship UME for macOS as an app bundle ([#215](https://github.com/stofu5678/ume_editor/issues/215)) ([d187945](https://github.com/stofu5678/ume_editor/commit/d187945dade94f8fb4a723fa1013c2853822ad4d))
* **platform:** open the file dialogs in Sakura's start folder ([#105](https://github.com/stofu5678/ume_editor/issues/105)) ([10aeb35](https://github.com/stofu5678/ume_editor/commit/10aeb35d6b40b60a75e8d91be1bd2448acde02c6))
* **plugin:** add Sakura's macro functions ([#89](https://github.com/stofu5678/ume_editor/issues/89)) ([8252663](https://github.com/stofu5678/ume_editor/commit/8252663ff6c6c686e6537fa892f2e4e60c202a8e))
* **plugin:** add the JSON-RPC macro host ([#25](https://github.com/stofu5678/ume_editor/issues/25)) ([dd1be8e](https://github.com/stofu5678/ume_editor/commit/dd1be8ee155034261d281c76ba9365c99c25dfce))
* **plugin:** let macros call every Sakura macro command ([#81](https://github.com/stofu5678/ume_editor/issues/81)) ([c9a43f0](https://github.com/stofu5678/ume_editor/commit/c9a43f0770abf607ede88b37198f1cffe5e4935a))
* **plugin:** run Ruby and PHP macros, and .mjs on Node.js ([#67](https://github.com/stofu5678/ume_editor/issues/67)) ([427eca5](https://github.com/stofu5678/ume_editor/commit/427eca51bc741d220feb8975656469047553d048))
* **plugin:** run Sakura's macro functions through the commands ([#44](https://github.com/stofu5678/ume_editor/issues/44)) ([38420fe](https://github.com/stofu5678/ume_editor/commit/38420fe975f4d9ec232334309ec6fc2745345a4d))
* **print:** lay out pages for printing and preview ([#32](https://github.com/stofu5678/ume_editor/issues/32)) ([c3a1269](https://github.com/stofu5678/ume_editor/commit/c3a126903a238a6b21dbf89f92a17ade0573d46d))
* **print:** preview and print documents on macOS, Windows and Linux ([#47](https://github.com/stofu5678/ume_editor/issues/47)) ([47fd508](https://github.com/stofu5678/ume_editor/commit/47fd508837ba92472d3eb349278c79cae1fddb32))
* **regex:** build Onigmo and search lines through a regex trait ([#30](https://github.com/stofu5678/ume_editor/issues/30)) ([61207c7](https://github.com/stofu5678/ume_editor/commit/61207c7be1df1348fd2de5b14dd86175db9c3e5f))
* **regex:** search and replace with Sakura's regex options ([#38](https://github.com/stofu5678/ume_editor/issues/38)) ([31e56d2](https://github.com/stofu5678/ume_editor/commit/31e56d297a7125b05b86c78c097e70ade16c0598))
* **script:** add MicroPython's re module ([#101](https://github.com/stofu5678/ume_editor/issues/101)) ([14ea0f5](https://github.com/stofu5678/ume_editor/commit/14ea0f5369d676aa4fed8f785485938df789ad55))
* **script:** run .js macros on a bundled QuickJS ([#72](https://github.com/stofu5678/ume_editor/issues/72)) ([2cf5dea](https://github.com/stofu5678/ume_editor/commit/2cf5dea99e2918f63b05a4faf7f6a8a09865b605))
* **script:** run .mruby macros on a bundled mruby ([#77](https://github.com/stofu5678/ume_editor/issues/77)) ([2a1c0b5](https://github.com/stofu5678/ume_editor/commit/2a1c0b57e3afee5de9082ebd231bd8fc99f9b97e))
* **script:** run .upy macros on a bundled MicroPython ([#73](https://github.com/stofu5678/ume_editor/issues/73)) ([45685ac](https://github.com/stofu5678/ume_editor/commit/45685acf08f1160c59fe9e0e0fae35c0d079712e))
* **script:** run Lua macros in a bundled script host ([#69](https://github.com/stofu5678/ume_editor/issues/69)) ([68113cc](https://github.com/stofu5678/ume_editor/commit/68113ccca118b52dac6f531e0eb558f9c97f552d))
* **ui:** add regex keywords, bracket pairs, the ruler and the view's lines ([#118](https://github.com/stofu5678/ume_editor/issues/118)) ([461cdf4](https://github.com/stofu5678/ume_editor/commit/461cdf41aaaa3dc57c71eec29ca291598f82aa4d))
* **ui:** add Sakura's common settings dialog ([#115](https://github.com/stofu5678/ume_editor/issues/115)) ([c5bd044](https://github.com/stofu5678/ume_editor/commit/c5bd044c433ad6a3033a427deae6533029d9e078))
* **ui:** add Sakura's custom menu page to the common settings ([#144](https://github.com/stofu5678/ume_editor/issues/144)) ([67b2a12](https://github.com/stofu5678/ume_editor/commit/67b2a12e93b7df43dee7766951a7d2638bf9f673))
* **ui:** add Sakura's diff marks and file comparison ([#93](https://github.com/stofu5678/ume_editor/issues/93)) ([a613d93](https://github.com/stofu5678/ume_editor/commit/a613d93a1102c2401ff0b9777e42af069b532074))
* **ui:** add Sakura's file location, terminal, view mode and save-all functions ([#76](https://github.com/stofu5678/ume_editor/issues/76)) ([3b96503](https://github.com/stofu5678/ume_editor/commit/3b96503cb210aec155efed1fccc8e881b0d7a4a8))
* **ui:** add Sakura's file tree ([#191](https://github.com/stofu5678/ume_editor/issues/191)) ([937da52](https://github.com/stofu5678/ume_editor/commit/937da5257d0fee9afd9cea727f68a88189c7cb5f))
* **ui:** add Sakura's font dialog and the font settings ([#150](https://github.com/stofu5678/ume_editor/issues/150)) ([81f5619](https://github.com/stofu5678/ume_editor/commit/81f56190b114aad44b87fc6c7b26f11ffa9cb851))
* **ui:** add Sakura's Grep ([#90](https://github.com/stofu5678/ume_editor/issues/90)) ([5651222](https://github.com/stofu5678/ume_editor/commit/565122290ba84da005175cd08258326acef72556))
* **ui:** add Sakura's Grep replace ([#94](https://github.com/stofu5678/ume_editor/issues/94)) ([3a6ed13](https://github.com/stofu5678/ume_editor/commit/3a6ed132260959db61d81ee8c9f1dc82e2100295))
* **ui:** add Sakura's incremental search ([#86](https://github.com/stofu5678/ume_editor/issues/86)) ([fe1531e](https://github.com/stofu5678/ume_editor/commit/fe1531ef90dfacc8baf96a80c55089e9b1b4fadf))
* **ui:** add Sakura's input completion, command list and version information ([#87](https://github.com/stofu5678/ume_editor/issues/87)) ([31969cd](https://github.com/stofu5678/ume_editor/commit/31969cd280f27fb449603e778a889240e584299c))
* **ui:** add Sakura's key assignment page to the common settings ([#142](https://github.com/stofu5678/ume_editor/issues/142)) ([7d925b9](https://github.com/stofu5678/ume_editor/commit/7d925b975db42f27abd84b61bafc07458f5a82d0))
* **ui:** add Sakura's keyword help and the support page ([#156](https://github.com/stofu5678/ume_editor/issues/156)) ([452dc42](https://github.com/stofu5678/ume_editor/commit/452dc42f1b67ad83b3e8117711012e20c90cfc1b))
* **ui:** add Sakura's keyword sets page to the common settings ([#146](https://github.com/stofu5678/ume_editor/issues/146)) ([7b77023](https://github.com/stofu5678/ume_editor/commit/7b770238212f09482fd20b050a867de1a7fe1c98))
* **ui:** add Sakura's minimap ([#205](https://github.com/stofu5678/ume_editor/issues/205)) ([b69eb2a](https://github.com/stofu5678/ume_editor/commit/b69eb2a35c291eb909a0adfae0da79b08df5aec2))
* **ui:** add Sakura's outline analysis ([#117](https://github.com/stofu5678/ume_editor/issues/117)) ([44b5d15](https://github.com/stofu5678/ume_editor/commit/44b5d15671854eced9295083db5f3e3fa996e96b))
* **ui:** add Sakura's print settings dialog ([#167](https://github.com/stofu5678/ume_editor/issues/167)) ([c4bc656](https://github.com/stofu5678/ume_editor/commit/c4bc656d433bc13f8c611d208187a277e6b11388))
* **ui:** add Sakura's right-click and custom menus ([#114](https://github.com/stofu5678/ume_editor/issues/114)) ([cb21229](https://github.com/stofu5678/ume_editor/commit/cb21229cf5a588b0a38564bf74888c03304290bf))
* **ui:** add Sakura's tab bar and groups inside UME windows ([#104](https://github.com/stofu5678/ume_editor/issues/104)) ([6bcd686](https://github.com/stofu5678/ume_editor/commit/6bcd686cc92180676447d1d14e177353862e595a))
* **ui:** add Sakura's tab list menu, the bar close button and the tab caption format ([#141](https://github.com/stofu5678/ume_editor/issues/141)) ([d676d0e](https://github.com/stofu5678/ume_editor/commit/d676d0e11b379b66e3cc24ddd8fc6d6bb80a2595))
* **ui:** add Sakura's toolbar and function key bar ([#125](https://github.com/stofu5678/ume_editor/issues/125)) ([1b3179b](https://github.com/stofu5678/ume_editor/commit/1b3179bdb04c15270f8bf7312d139913c053a05e))
* **ui:** add Sakura's type settings dialog ([#128](https://github.com/stofu5678/ume_editor/issues/128)) ([ff0af51](https://github.com/stofu5678/ume_editor/commit/ff0af510b3f47d53c9ad1e20f73be5023b25aa4c))
* **ui:** add Sakura's window list, next/previous window and arrange functions ([#88](https://github.com/stofu5678/ume_editor/issues/88)) ([84df143](https://github.com/stofu5678/ume_editor/commit/84df143206b48116b940cf0208f29af44e11064d))
* **ui:** add six more pages to the common settings ([#126](https://github.com/stofu5678/ume_editor/issues/126)) ([7310a83](https://github.com/stofu5678/ume_editor/commit/7310a83472c483dc44c05f6ec0726be81f483c6e))
* **ui:** add the file tree settings dialog ([#203](https://github.com/stofu5678/ume_editor/issues/203)) ([addfcab](https://github.com/stofu5678/ume_editor/commit/addfcaba1a90a5c5b0783200796ed891b8126c8d))
* **ui:** add the last three pages of the type settings ([#133](https://github.com/stofu5678/ume_editor/issues/133)) ([e5ccbc3](https://github.com/stofu5678/ume_editor/commit/e5ccbc3b5eb92ff730411ceb2a81bf1fb3ee4758))
* **ui:** add the regex keyword and keyword help lists to the type settings ([#140](https://github.com/stofu5678/ume_editor/issues/140)) ([c29d2b9](https://github.com/stofu5678/ume_editor/commit/c29d2b973a1a74a6a0d43e3193bc00b635275e36))
* **ui:** add the tag jump list, direct tag jumps and making tag files ([#116](https://github.com/stofu5678/ume_editor/issues/116)) ([9fa15f4](https://github.com/stofu5678/ume_editor/commit/9fa15f4e0a61ff34ebae888bd17d527ba35cd30a))
* **ui:** add the toolbar search box and the open button's drop-down ([#157](https://github.com/stofu5678/ume_editor/issues/157)) ([554a92b](https://github.com/stofu5678/ume_editor/commit/554a92bcd5199fbd815915ea6411bf1bfa0676f1))
* **ui:** apply Sakura's settings file to the editor ([#46](https://github.com/stofu5678/ume_editor/issues/46)) ([ff87e88](https://github.com/stofu5678/ume_editor/commit/ff87e8829cd9f5dd210cb39a37bc4b13f6877d4a))
* **ui:** ask to reload a file that another program changed ([#137](https://github.com/stofu5678/ume_editor/issues/137)) ([b9b98b6](https://github.com/stofu5678/ume_editor/commit/b9b98b661b0cbc4e0c258ebfcf7b45c2aeffaccc))
* **ui:** choose the encoding and the line ending in the save dialog ([#162](https://github.com/stofu5678/ume_editor/issues/162)) ([4b19c6e](https://github.com/stofu5678/ume_editor/commit/4b19c6e8e2b6fcc85dca22e44b74e5d0030b8de4))
* **ui:** choose the encoding, BOM and line ending on Save As ([#54](https://github.com/stofu5678/ume_editor/issues/54)) ([36991e8](https://github.com/stofu5678/ume_editor/commit/36991e8e91a0cf9a14adaf3663a7ce7186f6e1b1))
* **ui:** color comments, strings, numbers and keywords by document type ([#106](https://github.com/stofu5678/ume_editor/issues/106)) ([b9649e6](https://github.com/stofu5678/ume_editor/commit/b9649e6d79d2fb39faafdbba29e84685ceba3766))
* **ui:** find and replace text like Sakura ([#50](https://github.com/stofu5678/ume_editor/issues/50)) ([28abd66](https://github.com/stofu5678/ume_editor/commit/28abd66304aaf433d634b3e42925491856058c34))
* **ui:** give the controls accessibility names ([#169](https://github.com/stofu5678/ume_editor/issues/169)) ([673c5ab](https://github.com/stofu5678/ume_editor/commit/673c5abcaf21899068a7352915f81341fe215da6))
* **ui:** let scripts call every UI command and wait for it to finish ([#107](https://github.com/stofu5678/ume_editor/issues/107)) ([3cf6ba2](https://github.com/stofu5678/ume_editor/commit/3cf6ba22a37abad4180f562c91c888424ba62413))
* **ui:** lock open files against other programs like Sakura ([#145](https://github.com/stofu5678/ume_editor/issues/145)) ([08ccc5b](https://github.com/stofu5678/ume_editor/commit/08ccc5b06f78a8a64afd685a68f1d1510d0cea86))
* **ui:** make Sakura's backup files when saving ([#134](https://github.com/stofu5678/ume_editor/issues/134)) ([cdd525f](https://github.com/stofu5678/ume_editor/commit/cdd525f910331f813612d67c69ad8a9eff6536c0))
* **ui:** name functions like Sakura everywhere and import key assignments ([#153](https://github.com/stofu5678/ume_editor/issues/153)) ([2d12f5f](https://github.com/stofu5678/ume_editor/commit/2d12f5f6206bcb124c3b14c65e379491de9a8d6d))
* **ui:** name the input fields for screen readers ([#189](https://github.com/stofu5678/ume_editor/issues/189)) ([91c0671](https://github.com/stofu5678/ume_editor/commit/91c06710a289316fe4a3ad6968664aa095708fe2))
* **ui:** name the popup menu items and expose disabled controls ([#177](https://github.com/stofu5678/ume_editor/issues/177)) ([ba9ef30](https://github.com/stofu5678/ume_editor/commit/ba9ef30a03a59add6f92c20e7ac856377a39459f))
* **ui:** offer Sakura's file types in the save dialog and decode MIME headers ([#143](https://github.com/stofu5678/ume_editor/issues/143)) ([989a68c](https://github.com/stofu5678/ume_editor/commit/989a68c2f4dce4b3b36fb34d5f2999c412a8db45))
* **ui:** open a document in a GPUI window and edit it with commands ([#39](https://github.com/stofu5678/ume_editor/issues/39)) ([561ec43](https://github.com/stofu5678/ume_editor/commit/561ec43f977383a1b38da2e0ad9f80c24cae10dd))
* **ui:** open Sakura's tab menu on a right click ([#132](https://github.com/stofu5678/ume_editor/issues/132)) ([c903dcf](https://github.com/stofu5678/ume_editor/commit/c903dcfa049b6f263bd2a19120d5008a2c26837b))
* **ui:** read the user's main menu and add the main menu page ([#152](https://github.com/stofu5678/ume_editor/issues/152)) ([8f9e06d](https://github.com/stofu5678/ume_editor/commit/8f9e06de9b14002958a8b37307e0008e89717550))
* **ui:** record, save and run macros from the window ([#52](https://github.com/stofu5678/ume_editor/issues/52)) ([20668a3](https://github.com/stofu5678/ume_editor/commit/20668a3805c31e699979fd29722d1a6dba6542f0))
* **ui:** register macros and run them from keys, menus and the toolbar ([#147](https://github.com/stofu5678/ume_editor/issues/147)) ([745b096](https://github.com/stofu5678/ume_editor/commit/745b09613f6606657978a29a44973ffa530bd947))
* **ui:** remember recent files and folders ([#95](https://github.com/stofu5678/ume_editor/issues/95)) ([4473c5b](https://github.com/stofu5678/ume_editor/commit/4473c5b7b0083ca7f973a0b0235c3f98bf28eaf0))
* **ui:** remember the search and replace strings as Sakura does ([#98](https://github.com/stofu5678/ume_editor/issues/98)) ([1f87c09](https://github.com/stofu5678/ume_editor/commit/1f87c092bef33c59e99fb8a7e808d4b3529bebe5))
* **ui:** run external commands like Sakura ([#129](https://github.com/stofu5678/ume_editor/issues/129)) ([c465488](https://github.com/stofu5678/ume_editor/commit/c4654888c1095bb264d5604b42d6e36e005473be))
* **ui:** search and replace with regular expressions ([#79](https://github.com/stofu5678/ume_editor/issues/79)) ([11104c4](https://github.com/stofu5678/ume_editor/commit/11104c4fd2ed804b21dfdd481e8983b5dc77f530))
* **ui:** show file names like Sakura and add an editable list to the settings ([#138](https://github.com/stofu5678/ume_editor/issues/138)) ([e97d1ea](https://github.com/stofu5678/ume_editor/commit/e97d1ea57a5fb234bafce6cecf1c5b0555e0c9e7))
* **ui:** show Sakura's check marks in the menus ([#124](https://github.com/stofu5678/ume_editor/issues/124)) ([1597d75](https://github.com/stofu5678/ume_editor/commit/1597d75c5e5a11b2ff6276986f4f41e57e035e37))
* **ui:** show Sakura's icons in the menus and add the toolbar page ([#136](https://github.com/stofu5678/ume_editor/issues/136)) ([30c54f5](https://github.com/stofu5678/ume_editor/commit/30c54f5d39d5bb83c3e1e2536e63505b4a25b042))
* **ui:** show Sakura's main menu and page through the text like Sakura ([#49](https://github.com/stofu5678/ume_editor/issues/49)) ([ffeee4a](https://github.com/stofu5678/ume_editor/commit/ffeee4a71444f55bfebe1e6a160614c5cc55d2cf))
* **ui:** show the character code and the selection in the status bar ([#135](https://github.com/stofu5678/ume_editor/issues/135)) ([84254de](https://github.com/stofu5678/ume_editor/commit/84254de4e75d1122455155a2c4b1d4c4b60235f9))
* **ui:** split the status bar into Sakura's parts and add the charset dialog ([#151](https://github.com/stofu5678/ume_editor/issues/151)) ([b23414c](https://github.com/stofu5678/ume_editor/commit/b23414c6bc032120cc07afdac7cb3726dcdaa6c7))
* **ui:** split the window into panes of the same document ([#91](https://github.com/stofu5678/ume_editor/issues/91)) ([1d97098](https://github.com/stofu5678/ume_editor/commit/1d97098954d8fca1aa1458c5b0b472711f6d1586))


### Bug Fixes

* **deps:** update rustls-webpki to 0.103.16 for RUSTSEC-2026-0382 ([#172](https://github.com/stofu5678/ume_editor/issues/172)) ([8ab789f](https://github.com/stofu5678/ume_editor/commit/8ab789f3868733a1b8c0500d4fb12b8df6c62448))
* **edit:** paste a copied box as a box and sort a box selection by its columns ([#194](https://github.com/stofu5678/ume_editor/issues/194)) ([69794db](https://github.com/stofu5678/ume_editor/commit/69794db98cee2017f599c52b91145125f2a83141))
* **grep:** match the line ending in Grep regular expressions as Sakura does ([#201](https://github.com/stofu5678/ume_editor/issues/201)) ([ce9a89b](https://github.com/stofu5678/ume_editor/commit/ce9a89bd434cc0ce91a45f96451bbccb81139eff))
* keep Sakura's command-line options and test the real executables on every platform ([#165](https://github.com/stofu5678/ume_editor/issues/165)) ([5fed43a](https://github.com/stofu5678/ume_editor/commit/5fed43ab9e6ea9a4b0c3f20b2b83848aaa00881a))
* **macros:** read ChgmodEOL and GoLineTop arguments as Sakura does ([#209](https://github.com/stofu5678/ume_editor/issues/209)) ([d381b5c](https://github.com/stofu5678/ume_editor/commit/d381b5cb2bf00866d6a31a3d86954d411228ac42))
* **platform:** lay out the macOS save panel's encoding and line-ending lists in a row at the right ([#217](https://github.com/stofu5678/ume_editor/issues/217)) ([bdf63a8](https://github.com/stofu5678/ume_editor/commit/bdf63a80e00c469cc8d0d62a660093fe2538d1ce))
* **plugin:** answer a macro call whose command is unavailable ([#61](https://github.com/stofu5678/ume_editor/issues/61)) ([569f84e](https://github.com/stofu5678/ume_editor/commit/569f84ed3f5b911eadaf1dd9c098b4b34a57163d))
* save on macOS file systems without F_FULLFSYNC ([#213](https://github.com/stofu5678/ume_editor/issues/213)) ([e1e7872](https://github.com/stofu5678/ume_editor/commit/e1e787242c6435bed0616fa61add140addeed225))
* **search:** let regular expressions match the line ending as Sakura does ([#197](https://github.com/stofu5678/ume_editor/issues/197)) ([671057c](https://github.com/stofu5678/ume_editor/commit/671057c6e2f023b780c89fd728a099f615f054bc))
* **ui:** describe UME Editor in the version dialog as the user wrote it ([#121](https://github.com/stofu5678/ume_editor/issues/121)) ([eb67c55](https://github.com/stofu5678/ume_editor/commit/eb67c559952b1cdaf5db639b190004f112dfd069))
* **ui:** give gpui-component its icons on every OS ([#63](https://github.com/stofu5678/ume_editor/issues/63)) ([06795e0](https://github.com/stofu5678/ume_editor/commit/06795e0a8082e3994c4354b4289e72ada330364b))
* **ui:** hide tab tooltips under the tab menu, scroll the Grep panel and draw [EOF] in its box ([#190](https://github.com/stofu5678/ume_editor/issues/190)) ([4c480ea](https://github.com/stofu5678/ume_editor/commit/4c480eaa46f12b2d9d4f0c91238a736254de4464))
* **ui:** keep Tab in the editor instead of moving the focus ([#182](https://github.com/stofu5678/ume_editor/issues/182)) ([303ff00](https://github.com/stofu5678/ume_editor/commit/303ff008811a224ce2ac66b02ba784795eb019d3))
* **ui:** keep the find dialog's buttons inside and show the settings pages' scrollbar ([#181](https://github.com/stofu5678/ume_editor/issues/181)) ([274c9f5](https://github.com/stofu5678/ume_editor/commit/274c9f5ad3b48e8b6853cbf983e0c2ca43358c4c))
* **ui:** let long menus use the height of the window ([#64](https://github.com/stofu5678/ume_editor/issues/64)) ([3ba4053](https://github.com/stofu5678/ume_editor/commit/3ba4053bd27c8ddce8e5949e7e6d43b743db27b7))
* **ui:** name the dialogs, panes and controls a screen reader could not reach ([#204](https://github.com/stofu5678/ume_editor/issues/204)) ([5d39ad0](https://github.com/stofu5678/ume_editor/commit/5d39ad04a94b4f06d03b48502fbb7a0b785b2e1d))
* **ui:** name the main menu page's functions with the shared lookup ([#159](https://github.com/stofu5678/ume_editor/issues/159)) ([0856f29](https://github.com/stofu5678/ume_editor/commit/0856f295991a4a2a095a32e47fbecb88fa09e44c))
* **ui:** open a menu run by a key at the mouse pointer ([#119](https://github.com/stofu5678/ume_editor/issues/119)) ([9dec693](https://github.com/stofu5678/ume_editor/commit/9dec6935822bda5d97451d52df70417db58aef8f))
* **ui:** open files dropped anywhere on the window ([#123](https://github.com/stofu5678/ume_editor/issues/123)) ([152edb1](https://github.com/stofu5678/ume_editor/commit/152edb1393e53e02e7f7f2aeeca6c1761f3a52d1))
* **ui:** say ウメエディタ where Sakura says サクラエディタ ([#212](https://github.com/stofu5678/ume_editor/issues/212)) ([ada4a96](https://github.com/stofu5678/ume_editor/commit/ada4a96961f31ea04a8aaa80df5b29df53045ced))
* **ui:** scroll a settings page taller than the window from its top ([#160](https://github.com/stofu5678/ume_editor/issues/160)) ([ae9df97](https://github.com/stofu5678/ume_editor/commit/ae9df97ae558bca905ec6ff8fea1e805c828c7f3))
* **ui:** select an input's text when the keyboard moves into it, and keep Tab inside every dialog ([#220](https://github.com/stofu5678/ume_editor/issues/220)) ([e1a6160](https://github.com/stofu5678/ume_editor/commit/e1a616022940f6faf0e00875cf3f9f8b13b629a9))
* **ui:** show the "no difference" message only when its check box is on ([#99](https://github.com/stofu5678/ume_editor/issues/99)) ([024e08c](https://github.com/stofu5678/ume_editor/commit/024e08cbc82cb76baa296e6c8b886f5a4b5e922c))
* **ui:** show UME Editor's name in the exit-all menu item ([#112](https://github.com/stofu5678/ume_editor/issues/112)) ([1ff7cca](https://github.com/stofu5678/ume_editor/commit/1ff7cca85bac2c304441b0a78a7fb45b9385d7e5))
* **ui:** use the upright face of a vertical font ([#171](https://github.com/stofu5678/ume_editor/issues/171)) ([8ef8ee4](https://github.com/stofu5678/ume_editor/commit/8ef8ee47e9ca469e6b7b0369c1c9ecb087b32688))
* **ume:** do not open a console window on Windows ([#65](https://github.com/stofu5678/ume_editor/issues/65)) ([2791558](https://github.com/stofu5678/ume_editor/commit/27915585f870d97ed3d55a0197dfe25712088502))
