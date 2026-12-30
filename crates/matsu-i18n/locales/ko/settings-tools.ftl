### The texts of these pages of the common settings: マクロ, プラグイン, シェル, ワンライナー,
### 生成 AI.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## マクロ (the dialog IDD_PROP_MACRO)

settings-macro-dir = 매크로 폴더
settings-macro-python-dir = Python 폴더
settings-macro-name = 이름(&N)
settings-macro-id = Id:
settings-macro-file = 파일(&F)
settings-macro-register = 적용(&A)
settings-macro-reload = 매크로를 실행할 때마다 파일 다시 불러오기(&L)
settings-macro-cancel-timer = 취소 확인 대기 시간
settings-macro-cancel-timer-after = 초
settings-macro-auto-run = 자동 실행:
settings-macro-on-opened = 새로 만들기/파일 열기 후(&O)
settings-macro-on-type-changed = 형식 변경 후(&T)
settings-macro-on-save = 파일 저장 전(&S)
settings-macro-list-number = 번호
settings-macro-list-name = 매크로 이름
settings-macro-list-file = 파일 이름
settings-macro-list-reload = 매번 읽기
settings-macro-list-auto-run = 자동 실행
settings-macro-choose-dir = 매크로 폴더 선택

## プラグイン (the dialog IDD_PROP_PLUGIN)

settings-plugin-enable = 플러그인 기능 사용(&E)
settings-plugin-open-folder = 폴더 열기(&F)
settings-plugin-search-new = 새 플러그인 추가(&I)
settings-plugin-install-zip = ZIP 플러그인 설치(&Z)
settings-plugin-list = 플러그인 목록
settings-plugin-remove = 제거(&R)
settings-plugin-option = 설정(&P)
settings-plugin-readme = ReadMe(&M)
settings-plugin-url = 배포 사이트(&D)
settings-plugin-description = 설명
settings-plugin-author = 만든 이
settings-plugin-version = 버전
settings-plugin-list-number = 번호
settings-plugin-list-name = 플러그인 이름
settings-plugin-list-state = 상태
settings-plugin-list-folder = 폴더
settings-plugin-state-added = 추가
settings-plugin-state-updated = 업데이트
settings-plugin-state-deleted = 제거
settings-plugin-cannot-set-options =
    플러그인을 이 창에서 불러오지 않았거나 폴더가 달라서
    설정을 변경할 수 없습니다
settings-plugin-cannot-open-readme = ReadMe 파일을 열 수 없습니다
settings-plugin-no-readme = ReadMe 파일을 찾을 수 없습니다{" "}
settings-plugin-cannot-create-folder = 플러그인 폴더를 만들 수 없습니다
settings-plugin-no-folder = 플러그인 폴더가 없습니다
settings-plugin-nothing-new = 새 플러그인을 찾지 못했습니다
settings-plugin-canceled = 취소되었습니다
settings-plugin-remove-question = '{ $folder }' 플러그인을 목록에서 제거하시겠습니까?
settings-plugin-same-id-question =
    같은 플러그인이 다른 이름으로 설치되어 있습니다. 덮어쓰시겠습니까?
    {"  "}예: 새로운 '{ $new }' 사용
    {"  "}아니요: 이미 설치된 '{ $old }' 사용
settings-plugin-not-installed =
    '{ $folder }' 플러그인을 설치하지 못했습니다
    이유: { $reason }
settings-plugin-zip-not-installed =
    '{ $file }' 플러그인을 설치하지 못했습니다
    이유: { $reason }
settings-plugin-zip-question =
    '{ $file }' 플러그인은 이미 설치되어 있습니다
    덮어쓰시겠습니까?
settings-plugin-zip-not-unpacked =
    ZIP 플러그인 '{ $file }' 파일의 압축을 풀지 못했습니다
    { $reason }
settings-plugin-error-no-definition = 플러그인 정의 파일(plugin.def)이 없습니다
settings-plugin-error-no-id = Plugin.ID가 없습니다
settings-plugin-error-reserved-char = Plugin.ID에는 다음 문자를 사용할 수 없습니다: "{ $characters }"
settings-plugin-error-id-digit = Plugin.ID는 숫자로 시작할 수 없습니다
settings-plugin-error-table-full = 플러그인을 더 이상 등록할 수 없습니다
settings-plugin-error-same-id = 사용자가 취소함

## Texts of MATSU Editor: マクロ

settings-macro-dir-ref = ...
settings-macro-dir-ref-name = 매크로 폴더 찾아보기
settings-macro-python-ref = ...
settings-macro-python-ref-name = Python 폴더 찾아보기
settings-macro-list = 등록된 매크로

## Texts of MATSU Editor: プラグイン

settings-plugin-enable-one = 사용(&V)
settings-plugin-disable-one = 사용 안 함(&N)
settings-plugin-run-test = 시험 실행(&T)
settings-plugin-list-id = ID
settings-plugin-agreed = 동의한 파일
settings-plugin-state-enabled = 사용
settings-plugin-state-disabled = 사용 안 함
settings-plugin-state-changed = 변경됨(중지)
settings-plugin-state-stopped = 중지(계속 실패함)
settings-plugin-state-not-found = 찾을 수 없음
settings-plugin-state-added-enabled = 추가, 사용
settings-plugin-state-updated-enabled = 업데이트, 사용
settings-plugin-state-added-with-reason = 추가({ $reason })
settings-plugin-state-updated-with-reason = 업데이트({ $reason })
settings-plugin-unsupported-dll = DLL 플러그인은 사용할 수 없습니다
settings-plugin-unsupported-vbscript = VBScript는 사용할 수 없습니다
settings-plugin-unsupported-no-type = 종류가 지정되지 않았습니다
settings-plugin-unsupported-type = '{ $kind }' 종류는 사용할 수 없습니다
settings-plugin-error-id-too-long = Plugin.ID는 63자까지입니다
settings-plugin-error-folder-too-long = 폴더 이름은 63자까지입니다
settings-plugin-box-yes = 예
settings-plugin-box-no = 아니요
settings-plugin-box-add = 추가
settings-plugin-box-skip = 추가 안 함
settings-plugin-box-enable = 사용
settings-plugin-choose-zip = ZIP 파일을 선택하십시오
settings-plugin-add-question = '{ $folder }' 플러그인을 추가하시겠습니까? (추가하는 것만으로는 실행되지 않습니다)
settings-plugin-enable-question = '{ $name }' 플러그인을 사용하시겠습니까?
settings-plugin-definition-unreadable = 플러그인 정의 파일(plugin.def)을 읽을 수 없습니다
settings-plugin-folder-not-found = 플러그인 폴더를 찾을 수 없습니다
settings-plugin-files-unreadable =
    플러그인의 파일을 확인하지 못했습니다
    이유: { $reason }
settings-plugin-files-changed = 확인하는 동안 플러그인의 파일이 변경되었습니다. '사용'을 다시 누르십시오
settings-plugin-test-no-window = 플러그인을 실행할 문서 창이 없습니다
settings-plugin-test-not-enabled = '플러그인 기능 사용'이 선택되어 있지 않습니다. 선택하고 '확인'으로 저장한 후에 시도하십시오
settings-plugin-test-not-saved = '플러그인 기능 사용'을 '확인'으로 저장한 후에 시도하십시오
settings-plugin-confirm-name = 이름: { $value }
settings-plugin-confirm-author = 만든 이: { $value }
settings-plugin-confirm-version = 버전: { $value }
settings-plugin-confirm-url = 배포 사이트: { $value }
settings-plugin-confirm-folder = 폴더: { $value }
settings-plugin-confirm-none = (없음)
settings-plugin-confirm-folder-not-found = (찾을 수 없음)
settings-plugin-confirm-when = 실행 시점:
settings-plugin-confirm-languages = 사용하는 언어(실행 환경):
settings-plugin-confirm-item = • { $text }
settings-plugin-confirm-language = { $language }({ $interpreter })
settings-plugin-confirm-unknown-language = MATSU Editor가 인식하지 못하는 종류(.{ $extension })
settings-plugin-confirm-warning = 이 플러그인은 사용자의 권한으로 아무런 제한 없이 실행됩니다. 신뢰할 수 있는 출처의 플러그인만 사용하십시오.
settings-plugin-when-command = 메뉴, 도구 모음, 키로 선택했을 때(직접 선택했을 때만)
settings-plugin-when-editor-start = 창을 열었을 때 자동으로 실행
settings-plugin-when-editor-end = 창을 닫을 때 자동으로 실행
settings-plugin-when-document-open = 파일을 연 후에 자동으로 실행
settings-plugin-when-document-close = 파일을 닫기 전에 자동으로 실행
settings-plugin-when-before-save = 파일을 저장하기 전에 자동으로 실행
settings-plugin-when-after-save = 파일을 저장한 후에 자동으로 실행
settings-plugin-when-outline = 개요 분석을 할 때 실행
settings-plugin-when-smart-indent = 줄 바꿈 등을 입력한 후에 자동으로 실행
settings-plugin-when-complement = 자동 완성 후보를 찾을 때 실행
settings-plugin-when-unknown = (플러그인 정의에 실행 시점이 없습니다)

## シェル

settings-terminal-group-shell = 셸
settings-terminal-shell = 명령줄(&C):
settings-terminal-example-windows = 예: cmd.exe /K title "MATSU Editor"    pwsh.exe -NoLogo
settings-terminal-example-unix = 예: /bin/zsh -l    /usr/bin/fish --login
settings-terminal-shell-note =
    프로그램과 인수를 명령줄에 입력하는 대로 적습니다.
    비어 있으면 이 환경의 기본 셸을 사용합니다
    (Windows는 PowerShell, macOS와 Linux는 로그인 셸).
    macOS와 Linux에서는 ~나 $HOME이 확장되지 않습니다.
settings-terminal-group-scrollback = 스크롤백
settings-terminal-scrollback = 보관할 줄 수(&L):
settings-terminal-scrollback-note = 0줄에서 50000줄까지. 탭 하나당 10000줄에 약 29 MB의 메모리를 사용합니다.
settings-terminal-new-tabs-note =
    셸과 줄 수는 새로 여는 셸 탭부터 적용됩니다.
    열려 있는 탭은 그대로입니다.
settings-terminal-group-keyboard = 키보드
settings-terminal-option-as-meta = Option을 Meta로 사용(&M)
settings-terminal-option-as-meta-note =
    켜면 Option+키로 ESC와 그 키를 보냅니다.
    끄면 Option 키 조합에 해당하는 문자가 입력됩니다.
settings-terminal-problem-quote = 따옴표가 닫히지 않았습니다. 이 상태로 두면 기본 셸을 사용합니다.
settings-terminal-problem-no-program = 프로그램이 없습니다. 이 상태로 두면 기본 셸을 사용합니다.

## ワンライナー

settings-oneliner-name = 이름(&N)
settings-oneliner-id = Id:
settings-oneliner-command = 명령(&C)
settings-oneliner-register = 설정(&A)
settings-oneliner-output = 결과 위치(&O)
settings-oneliner-output-replace = 바꾸기
settings-oneliner-output-next-line = 다음 줄에 넣기
settings-oneliner-output-window = 출력 창에 표시
settings-oneliner-note =
    선택한 문자열(선택하지 않았으면 문서 전체)을 표준 입력으로 전달하고, 출력을 결과 위치에 넣습니다.
    명령은 한 줄로 적습니다. 셸은 '셸' 페이지에서 설정한 것을 사용합니다.
    명령이 없는 번호는 등록되지 않은 것입니다.
    생성형 AI로 보내려면 '생성형 AI' 페이지를 사용하십시오.
    상태가 '생성형 AI 슬롯'인 슬롯은 실행되지 않습니다. '생성형 AI' 페이지로 옮기지 못한 슬롯이며, 여기에서는 변경할 수 없습니다('생성형 AI' 페이지에 빈자리를 만들면 다음에 시작할 때 옮겨집니다).
settings-oneliner-list = 등록된 원라이너
settings-oneliner-list-number = 번호
settings-oneliner-list-name = 이름
settings-oneliner-list-command = 명령
settings-oneliner-list-output = 결과 위치
settings-oneliner-list-state = 상태
settings-oneliner-state-ai = 생성형 AI 슬롯
settings-oneliner-problem-name-break = 이름에는 줄 바꿈을 사용할 수 없습니다.
settings-oneliner-problem-command-break = 명령에는 줄 바꿈을 사용할 수 없습니다. 한 줄로 적으십시오.
settings-oneliner-problem-name-too-long = 이름이 너무 깁니다. { $max }자까지입니다(이모지 등은 2자로 셉니다).
settings-oneliner-problem-command-too-long = 명령이 너무 깁니다. { $max }자까지입니다(이모지 등은 2자로 셉니다).
settings-oneliner-problem-no-command = 명령이 없어 등록할 수 없습니다. 명령을 적거나 이름을 지우십시오.
settings-oneliner-problem-ai-slot = 이 슬롯은 아직 생성형 AI 슬롯이므로 변경할 수 없습니다. '생성형 AI' 페이지에 빈자리를 만들면 다음에 시작할 때 옮겨집니다.

## 生成 AI

settings-ai-modes-note =
    모드 a는 선택한 문자열(선택하지 않았으면 문서 전체)을 그대로 보냅니다. 모드 b는 입력한 지시를 추가하여 보냅니다.
    표준 입력에서 프롬프트를 읽을 수 있는 명령을 적습니다.
settings-ai-name = 이름(&N)
settings-ai-id = Id:
settings-ai-command = 명령(&C)
settings-ai-register = 설정(&A)
settings-ai-output = 결과 위치(&O)
settings-ai-output-replace = 바꾸기
settings-ai-output-next-line = 다음 줄에 넣기
settings-ai-output-log-only = 로그 탭에만
settings-ai-ask = 보내기 전에 확인(&K)
settings-ai-template = 템플릿(&T)
settings-ai-template-none = (선택하십시오)
settings-ai-template-claude-code = Claude Code
settings-ai-template-codex-cli = Codex CLI
settings-ai-put-template = 템플릿 넣기(&I)
settings-ai-template-note =
    템플릿은 명령에 예를 넣고 결과 위치를 '다음 줄에 넣기'로 설정합니다. 템플릿에는 지시가 없습니다.
    선택한 문자열이 그대로 프롬프트가 되어 표준 입력으로 전달됩니다.
    템플릿의 내용은 AI 도구의 버전에 따라 달라질 수 있습니다.
settings-ai-log-note =
    보내는 내용과 답변은 읽기 전용 로그 탭에 남습니다. 본문이 외부 서비스로 전송될 수 있습니다.
    명령에서 AI의 도구가 꺼져 있는지는 MATSU Editor가 알 수 없습니다.
    명령은 한 줄로 적습니다. 셸은 '셸' 페이지에서 설정한 것을 사용합니다. 명령이 없는 번호는 등록되지 않은 것입니다.
settings-ai-list = 생성형 AI 전송처
settings-ai-list-number = 번호
settings-ai-list-name = 이름
settings-ai-list-command = 명령
settings-ai-list-output = 결과 위치
settings-ai-list-ask = 보내기 전 확인
settings-ai-ask-yes = 함
settings-ai-ask-no = 안 함
