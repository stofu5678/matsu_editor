### The texts of the parts without a window of their own: the output of commands, printing, the dialogs and the
### windows of the system, and the settings of an older place. The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## Texts of Sakura Editor

system-box-title = MATSU Editor({ $bits })
system-exec-stopped = 중지했습니다.
system-exec-exit-code = 종료 코드: { $code }

## Texts of MATSU Editor: the dialogs of the system for files

system-dialog-unavailable = 파일 대화 상자를 사용할 수 없습니다: { $reason }
system-dialog-failed = 파일 대화 상자에서 오류가 발생했습니다: { $reason }
system-portal-failed = 포털이 실패를 반환했습니다
system-portal-no-name = D-Bus 연결에 이름이 없습니다
system-portal-no-answer = 포털이 응답하지 않습니다

## Texts of MATSU Editor: printing

system-print-no-dialog = 인쇄 대화 상자를 표시할 수 없습니다
system-print-no-token = 인쇄 포털의 응답에 token이 없습니다
system-print-failed = 인쇄하지 못했습니다
system-print-saved-instead = 인쇄 포털을 사용할 수 없습니다({ $reason }). PDF를 저장했습니다: { $path }
system-print-not-saved = 인쇄 포털을 사용할 수 없습니다({ $reason }). PDF도 저장할 수 없습니다: { $error }
system-print-bad-paper = 용지 크기가 올바르지 않습니다
system-print-no-pdf = PDF를 만들 수 없습니다: { $reason }
system-print-unreadable-font = 글꼴을 읽을 수 없습니다
system-print-no-font = 인쇄 글꼴을 찾을 수 없습니다: { $font }({ $variable } 변수로 지정할 수 있습니다)
system-print-dialog-error = 인쇄 대화 상자 오류 { $code }
system-print-no-printer = 프린터를 열 수 없습니다: { $printer }
system-print-no-resolution = 프린터의 해상도를 가져올 수 없습니다
system-print-cannot-make-font = 인쇄 글꼴을 만들 수 없습니다: { $font }
system-print-cannot-start = 인쇄를 시작할 수 없습니다
system-print-cannot-start-page = 페이지를 시작할 수 없습니다
system-print-cannot-draw = 문자를 그릴 수 없습니다
system-print-cannot-end-page = 페이지를 끝낼 수 없습니다
system-print-cannot-end = 인쇄를 끝낼 수 없습니다

## Texts of MATSU Editor: the association of file types (Linux)

system-association-not-installed = { $file } 파일을 찾을 수 없습니다. .deb나 .rpm으로 MATSU Editor를 설치하거나, tar.gz의 README.txt에 적힌 대로 이 파일을 ~/.local/share/applications/에 두십시오.
system-association-busy = 실행 중인 다른 MATSU Editor가 같은 파일 연결을 변경하고 있습니다. 끝난 후에 다시 누르십시오.

## Texts of MATSU Editor: what the system cannot do with a window or an input method

system-not-win32-window = Win32 창이 아닙니다
system-doc-icon-unsupported = 이 OS에서는 창의 아이콘을 문서마다 바꿀 수 없습니다
system-ime-unsupported = 이 OS에서는 프로그램이 IME를 켜고 끄거나 입력 모드를 정할 수 없습니다
system-ime-no-context = 입력 컨텍스트를 가져올 수 없습니다
system-reconvert-unsupported = 이 OS에서는 프로그램이 재변환을 시작할 수 없습니다(일본어 입력기에서 시작하십시오)
system-reconvert-not-accepted = 사용 중인 일본어 입력기는 재변환을 지원하지 않습니다
system-reconvert-refused = 일본어 입력기가 재변환을 받아들이지 않았습니다
system-window-placement = 창 배치(Wayland 컴포지터는 프로그램이 창을 움직이는 것을 허용하지 않습니다)
system-window-topmost = 항상 위에 표시
system-window-restore = 창을 원래 크기로 되돌리기
system-window-work-area = 작업 영역 가져오기
system-window-position = 창 위치 가져오기
system-window-move = 창 이동
system-window-change-topmost = 항상 위에 표시 전환
system-window-not-appkit = AppKit 창이 아님
system-window-main-thread = 주 스레드에서 화면 가져오기
system-window-screen = 화면 가져오기

## Texts of MATSU Editor: the settings of an older place, told once at the start
## $from and $to: a file or a folder

system-settings-copied = 프로그램 폴더에 있던 설정을 사용자별 위치로 복사했습니다({ $from } → { $to }. 원본 파일은 그대로 남겨 두었습니다)
system-settings-not-copied = 프로그램 폴더에 있던 설정을 사용자별 위치로 복사하지 못했습니다({ $from } → { $to }): { $reason }. 초기 설정으로 시작합니다. 필요하면 직접 복사하십시오
system-settings-migrated = { $old }의 설정을 이어받았습니다({ $from } → { $to } 복사. 이전 파일은 그대로 남겨 두었습니다)
system-settings-migrated-partly = { $old }의 설정을 이어받았습니다({ $from } → { $to } 복사. 이전 파일은 그대로 남겨 두었습니다). 설정 파일 이외의 파일 { $count }개는 복사하지 못했습니다
system-settings-not-migrated = { $old }의 설정을 이어받지 못했습니다: { $reason }({ $from }의 파일은 변경하지 않았습니다)
