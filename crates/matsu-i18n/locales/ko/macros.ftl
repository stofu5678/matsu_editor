### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## Texts of Sakura Editor

macro-cannot-write = 매크로 파일을 만들 수 없었습니다. { $path }: { $reason }
macro-nothing-to-save = 저장할 수 있는 매크로가 없습니다. 키 매크로만 저장할 수 있습니다.
macro-registered-failed = 매크로 { $number }({ $file }) 실행에 실패했습니다.
plugin-zip-unreadable = ZIP 파일에 액세스할 수 없습니다({ $reason })
macro-running = 매크로 실행 중...

## Texts of MATSU Editor: macros

macro-continue = 계속 실행
macro-box-title = MATSU Editor 매크로
macro-box-abort = 중단
macro-box-retry = 다시 시도
macro-box-ignore = 무시
macro-box-yes = 예
macro-box-no = 아니요
macro-box-try-again = 다시 실행
macro-box-continue = 계속
macro-open-button = 열기
macro-save-title = 키 매크로 저장
macro-save-button = 저장
macro-load-title = 키 매크로 불러오기
macro-load-button = 불러오기
macro-run-title = 매크로 실행
macro-run-button = 실행
macro-type-every-macro = 지원되는 모든 매크로
macro-type-key-macro = 키 매크로
macro-output = 매크로 출력
macro-output-running = 매크로 출력(실행 중)
macro-output-stop = 중지
macro-output-close = 닫기
macro-output-lines = 출력
macro-output-line-rest = …(나머지 { $count }자)

## Texts of MATSU Editor: why a macro does not run

macro-busy = 매크로를 실행하는 중입니다
macro-no-temporary-folder = 임시 폴더를 만들 수 없습니다: { $reason }
macro-bad-text = 매크로 문자열: { $reason }
macro-unknown-kind = 사용할 수 없는 매크로 종류입니다: { $kind }. mac, mjs, js, cjs, ts, py, rb, php, ps1, pl, lua, mruby, upy 중 하나를 사용하십시오
macro-unknown-extension = { $path }: 매크로의 확장명은 .mac, .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy 중 하나여야 합니다
macro-unknown-script-extension = { $path }: 매크로의 확장명은 .mjs, .js, .cjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript, .lua, .mruby, .upy 중 하나여야 합니다
macro-calls-itself = { $path }: 매크로가 자기 자신을 호출하고 있습니다
macro-nested-too-deep = { $path }: 매크로 중첩이 너무 깊습니다(최대 { $max }단계)
macro-only-on-macos = { $language } 매크로는 macOS에서만 실행할 수 있습니다(osascript가 필요합니다)
macro-cannot-prepare = 매크로를 준비하지 못했습니다: { $reason }
macro-cannot-read = { $path } 파일을 읽을 수 없었습니다(UTF-8로 저장하십시오): { $reason }
macro-cannot-start = { $language } 시작에 실패했습니다({ $program }): { $reason }. 설치되어 있는지, 위치가 올바르게 지정되어 있는지 확인하십시오
macro-cannot-choose-file = 파일을 선택할 수 없습니다: { $reason }

## Texts of MATSU Editor: the run of a macro, in the panel and the status bar

macro-started = 매크로 { $name } 실행을 시작합니다
macro-ended = 매크로 { $name }: { $result }
macro-result-timed-out = 제한 시간이 지나 중지했습니다({ $seconds }초)
macro-result-stopped = 중지했습니다
macro-result-ended = 정상적으로 종료되었습니다(종료 코드 0)
macro-result-failed = 오류로 종료되었습니다(종료 코드 { $code })
macro-result-crashed = 비정상적으로 종료되었습니다({ $status })
macro-result-no-python = { $result }. Python을 찾을 수 없습니다. 설치되어 있는지 확인하십시오
macro-key-stopped = 키 매크로의 { $count }번째 호출({ $name })에서 멈췄습니다
macro-key-stopped-because = 키 매크로의 { $count }번째 호출({ $name })에서 멈췄습니다: { $reason }

## Texts of MATSU Editor: why a plugin does not run
## 「有効にする」 is settings-plugin-enable-one, 「プラグインを有効にする」 is settings-plugin-enable, and OK is the button of the
## settings

plugin-waiting = 플러그인을 기다리는 중입니다
plugin-command-unusable = 이 플러그인 명령은 지금 사용할 수 없습니다(플러그인을 사용하도록 설정하지 않았거나 불러오지 않았습니다)
plugin-not-registered = 이 플러그인은 더 이상 등록되어 있지 않습니다
plugin-not-saved = 이 플러그인은 아직 저장되지 않았습니다. '확인'을 눌러 저장한 후에 시도하십시오
plugin-no-definition = plugin.def를 읽을 수 없습니다
plugin-not-enabled = 이 플러그인은 사용하도록 설정되어 있지 않습니다. '사용'을 누르고 '확인'을 눌러 저장한 후에 시도하십시오
plugin-files-changed = 파일이 변경되어 중지했습니다. '사용'을 다시 누르십시오
plugin-no-command = 이 플러그인에는 명령이 없습니다
plugin-jack-gone = 이 플러그인은 더 이상 이 연결 지점을 사용하지 않습니다
plugin-jack-needs-resident = 이 연결 지점은 상주하는 플러그인(plugin.def의 [Wsh]에 UseCache=1, 또는 [Matsu]에 Resident=1)만 사용할 수 있습니다
plugin-unknown-handler = 실행할 수 없습니다: { $handler }. 플러그인의 핸들러는 .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript(macOS만), .lua, .mruby, .upy 중 하나여야 합니다
plugin-stopped = 계속 실패하여 중지했습니다. '사용'을 다시 누르면 재개됩니다
plugin-stopped-short = 계속 실패하여 중지했습니다
plugin-call-running = 이전 호출이 아직 끝나지 않았습니다
plugin-handler-outside = 플러그인 폴더 밖에 있습니다: { $handler }. 폴더 안의 파일만 실행할 수 있습니다
plugin-file-not-agreed = 동의했을 때의 파일과 다릅니다: { $path }. '사용'을 다시 누르십시오
plugin-files-too-large = 플러그인의 파일을 전달할 수 없습니다: { $size } MiB를 초과합니다
plugin-files-too-many = 플러그인의 파일을 전달할 수 없습니다: 파일이 너무 많습니다

## Texts of MATSU Editor: the call of a plugin, in the panel, the status bar and the outline
## $name: the name of the plugin; $jack: the event, or Command; $handler: the file of the handler

plugin-busy = 플러그인 { $name }: 다른 플러그인이나 매크로가 실행되는 동안에는 실행할 수 없습니다
plugin-started = 플러그인 { $name }: { $jack }({ $handler }) 실행을 시작합니다
plugin-call = 플러그인 { $name }: { $jack }({ $handler })
plugin-result-ended = 정상적으로 종료되었습니다
plugin-result-failed = 오류로 종료되었습니다
plugin-result-died = 플러그인 프로세스가 끝났습니다({ $reason })
plugin-message = 플러그인 { $name }: { $message }
plugin-jack-message = 플러그인 { $name }: { $jack }: { $message }
plugin-failed-because = 플러그인 { $name }: { $result }: { $reason }
plugin-ended-early = 플러그인 { $name }: 끝나기 전에 중지했습니다
plugin-now-stopped = 계속 실패하여 이 플러그인을 중지했습니다. '사용'을 다시 누르면 재개됩니다

## Texts of MATSU Editor: why a ZIP file of a plugin is not installed
## They stand after a line of settings-plugin-zip-not-installed or settings-plugin-zip-not-unpacked.
## $name: a path in the ZIP file

plugin-zip-not-zip = ZIP 파일로 읽을 수 없습니다
plugin-zip-zip64 = ZIP64 형식의 ZIP 파일은 처리할 수 없습니다
plugin-zip-split = 여러 개로 나뉜 ZIP 파일은 처리할 수 없습니다
plugin-zip-encrypted = 암호화된 ZIP 파일은 처리할 수 없습니다
plugin-zip-method = 이 ZIP 파일의 압축 방식은 지원되지 않습니다
plugin-zip-too-large = ZIP 파일이 너무 큽니다({ $size } MiB까지)
plugin-zip-too-many-files = ZIP 파일에 들어 있는 파일이 너무 많습니다({ $count }개까지)
plugin-zip-contents-too-large = ZIP 파일의 내용이 너무 큽니다(파일 하나에 { $size } MiB, 전체 { $total } MiB까지)
plugin-zip-not-one-folder = ZIP 파일의 최상위에는 플러그인 폴더 하나만 두십시오
plugin-zip-bad-folder-name = 플러그인의 폴더 이름은 { $max }자까지이며 마침표(.)로 시작할 수 없습니다
plugin-zip-unsafe-path = 사용할 수 없는 경로가 있습니다: { $name }
plugin-zip-special-file = 링크나 장치 파일은 포함할 수 없습니다: { $name }
plugin-zip-duplicate = 같은 경로가 두 개 있습니다: { $name }
plugin-zip-corrupt = ZIP 파일의 내용이 손상되었습니다: { $name }
plugin-zip-cannot-write = 압축을 풀지 못했습니다({ $reason })
plugin-zip-id-characters = Plugin.ID에 사용할 수 없는 문자가 있습니다
