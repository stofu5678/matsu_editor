### The messages about files, tabs and windows: reading, saving and closing a file, its backup, lock and property, the
### file dialogs, the documents that are kept, the preview, the header of a page, and the messages of the editing
### functions.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## Reading a file

files-open-progress = { $name } 읽는 중 { $percent }% ({ $done } / { $total } MB)
files-open-unreadable =
    '{ $path }'
    파일을 열 수 없습니다.
    읽기 권한이 없습니다.
files-open-failed =
    '{ $path }'
    파일을 열 수 없었습니다.
files-open-too-large = 파일이 너무 큽니다({ $size }바이트. 열 수 있는 크기는 { $max }바이트까지입니다)
files-open-not-exist =
    { $path }
    이 파일은 존재하지 않습니다.

    저장하면 디스크에 이 파일이 만들어집니다.
files-open-big-question =
    '{ $path }'
    파일 크기가 { $size } MB 이상입니다. 여시겠습니까?
files-open-big-yes = 열기(Y)
files-open-big-no = 열지 않음(N)
files-open-whole-question =
    '{ $path }'
    크기가 { $size } MB이고 인코딩이 { $encoding }인 파일입니다.
files-open-whole-cost = 이 인코딩은 범위별로 나누어 읽을 수 없으므로 전체를 읽어 변환합니다. 시간이 걸리고, 파일 크기의 2~3배에 해당하는 메모리를 사용합니다. 읽으시겠습니까?
files-open-whole-yes = 읽기(Y)
files-open-changed-meanwhile = 읽는 동안 문서가 변경되어 열지 않았습니다: { $path }
files-reload-question =
    { $title }

    이 파일은 변경되었습니다.
    다시 불러오면 변경 내용이 사라집니다. 다시 불러오시겠습니까?
files-reload-yes = 다시 불러오기
files-open-invalid-name = 위의 파일 이름은 올바르지 않습니다. 파일 이름에는 다음 문자를 사용할 수 없습니다: \ / : * ? " < > |{" "}
files-open-no-counterpart = 해당하는 헤더(소스) 파일이 없습니다
files-insert-read-error = 파일을 읽는 중에 오류가 발생했습니다.

## Finding the line breaks of a huge file: the status bar, beside other cells

files-scan-progress = 줄 바꿈 위치를 찾는 중 { $percent }% (약 { $lines }줄)
files-scan-failed = 줄 바꿈 위치를 찾을 수 없어 읽기 전용으로 유지됩니다({ $reason })
files-scan-stopped = 중지됨
files-scan-done = 줄 바꿈 위치를 모두 찾았습니다({ $lines }줄)
files-scan-jump-waits = 줄 바꿈 위치를 모두 찾은 후에 이동합니다
files-scan-edit-refused = 줄 바꿈 위치를 찾는 동안에는 편집할 수 없습니다
files-scan-save-refused = 줄 바꿈 위치를 찾는 동안에는 저장할 수 없습니다.
files-scan-edit-incomplete = 파일을 끝까지 읽을 수 없어 편집할 수 없습니다
files-scan-save-incomplete = 파일을 끝까지 읽을 수 없어 저장할 수 없습니다.

## Closing a document or the editor

files-close-question =
    { $title }
    변경된 내용이 있습니다. 닫기 전에 저장하시겠습니까?
files-close-charset-question =
    { $title }
    텍스트는 변경되지 않았지만,
    인코딩이 변경되었습니다.
    닫기 전에 저장하시겠습니까?
files-close-save = 저장(Y)
files-close-dont-save = 저장 안 함(N)
files-close-exit-question = 현재 열려 있는 편집 창을 모두 닫고 종료하시겠습니까?
files-close-several-question = 여러 편집 창을 한꺼번에 닫으려고 합니다. 이 창들을 닫으시겠습니까?
files-close-grep-running = Grep을 실행하는 중입니다.
files-close-changed-meanwhile = 플러그인을 기다리는 동안 문서가 변경되어 닫지 않았습니다

## Saving

files-save-save-running = { $name } 저장 중 (중지: Esc)
files-save-save-progress = { $name } 저장 중 { $percent }% ({ $done } / { $total } MB) (중지: Esc)
files-save-check-running = { $name } 검사 중 (중지: Esc)
files-save-check-progress = { $name } 검사 중 { $percent }% ({ $done } / { $total } MB) (중지: Esc)
files-save-backup-running = { $name } 백업 중 (중지: Esc)
files-save-backup-progress = { $name } 백업 중 { $percent }% ({ $done } / { $total } MB) (중지: Esc)
files-save-stopped = 저장을 중지했습니다
files-save-running = 저장하는 동안에는 사용할 수 없습니다(중지: Esc)
files-save-dialog-open = 별도의 '다른 이름으로 저장' 창에서 설정을 선택하는 중입니다
files-save-not-needed = 변경된 내용이 없어 저장하지 않았습니다
files-save-done = 저장했습니다: { $path }
files-save-note-substituted = {" "}(문자 { $count }개를 '?'로 바꿨습니다)
files-save-note-hard-links = {" "}(하드 링크된 다른 이름의 파일은 이전 내용 그대로입니다)
files-save-note = {" "}({ $note })
files-save-note-attributes = 만든 날짜와 시간, 명명된 스트림, ACL은 유지하지 못했습니다
files-save-note-leftover = 임시 사본을 삭제할 수 없었습니다: { $path }
files-save-view-mode = 보기 모드에서는 같은 파일에 저장할 수 없습니다.
files-save-other-window =
    '{ $path }'
    파일을 저장할 수 없습니다.
    다른 창에서 사용 중입니다.
files-save-other-app =
    '{ $path }'
    파일을 저장할 수 없습니다.
    경로가 존재하지 않거나 다른 응용 프로그램에서 사용 중일 수 있습니다.
files-changed-outside =
    { $title }
    이 파일은 외부 편집기 등에서 변경되었습니다.
files-save-restored-question = 지난번에 저장하지 않은 내용으로 덮어쓰시겠습니까?
files-save-restored-yes = 덮어쓰기(Y)
files-save-eol-question =
    줄 끝 문자가 섞여 있습니다.
    현재 입력할 줄 끝 문자인 { $name } 하나로 통일하시겠습니까?
files-save-eol-unify = 통일(Y)
files-save-eol-keep = 그대로 저장(N)
files-save-unmappable-question =
    { $encoding } 인코딩으로 저장하려고 하지만,
    인코딩 변환으로 일부 문자 정보가 손실됩니다.
    저장을 계속하시겠습니까?
files-save-unmappable-first =
    첫 위치: { $line }줄 { $column }열, 문자 [{ $char }] { $code }
    전체 { $total }자
    '해당 위치로 이동'을 선택하면 저장하지 않고 그 위치로 이동합니다
files-save-unmappable-total = 전체 { $total }자
files-save-unmappable-continue = 저장 계속(Y)
files-save-unmappable-stop = 저장 중지(N)
files-save-unmappable-go = 해당 위치로 이동
files-save-failed =
    '{ $path }'
    파일을 저장할 수 없었습니다.
files-save-error-read-only = 쓰기가 금지되어 있습니다
files-save-error-no-space =
    디스크의 여유 공간이 부족합니다(최대 { $needed } MiB 필요, 여유 공간 { $available } MiB)
    원본 파일은 변경되지 않았습니다
files-save-error-no-temp =
    이 파일의 폴더에는 임시 파일을 만들 수 없어 저장할 수 없습니다(이 저장 방식은 매우 큰 파일이나 바이트열을 쓸 때처럼 원본 파일에 직접 쓰지 않습니다)
    원본 파일은 변경되지 않았습니다. 다른 이름으로 저장하십시오
files-save-error-put-back =
    쓰지 못했습니다({ $cause })
    사본을 사용하여 원래 내용으로 되돌렸습니다. 원본 파일은 변경되지 않았습니다
files-save-error-damaged =
    쓰지 못했고({ $cause }), 원래대로 되돌리지도 못했습니다({ $error })
    파일이 손상되었을 수 있습니다. 원래 내용의 사본이 다음 위치에 남아 있습니다
    { $copy }
files-save-error-other =
    { $reason }
    원본 파일은 변경되지 않았습니다
files-write-failed =
    파일에 쓰지 못했습니다.

    { $path }
files-write-failed-why =
    파일에 쓰지 못했습니다.
    { $path }
    { $reason }
files-write-no-temp =
    '{ $path }'
    파일을 저장할 수 없습니다.
    이 파일의 폴더에는 임시 파일을 만들 수 없어 쓸 수 없습니다. 다른 이름으로 저장하십시오.
files-write-error = 파일에 쓰는 중에 오류가 발생했습니다.

## The backup before a save

files-backup-question =
    변경하기 전에 백업 파일을 만듭니다.
    백업 파일을 만드시겠습니까?  [아니요(N)]를 선택하면 백업을 만들지 않고 파일을 덮어쓰거나 새 이름으로 저장합니다.
files-backup-to-trash = 만든 백업 파일은 휴지통에 넣습니다.
files-backup-bad-path =
    백업 위치의 경로를 만드는 중에 오류가 발생했습니다.
    경로가 너무 길거나 형식이 올바르지 않습니다.
    백업을 만들지 않고 덮어써서 저장하시겠습니까?
files-backup-failed = 백업을 만들지 못했습니다. 계속해서 원본 파일을 덮어쓰시겠습니까?
files-backup-delete-failed = 삭제 실패
files-backup-move-failed = 이동 실패

## The dialogs for files

files-dialog-open = 파일 열기
files-dialog-folder = 폴더 선택
files-dialog-save = 다른 이름으로 저장
files-dialog-recent-files = 최근 파일(&F):
files-dialog-recent-folders = 최근 폴더(&D):
files-dialog-type-user = 사용자 지정
files-dialog-type-text = 텍스트 파일
files-dialog-type-all = 모든 파일
files-dialog-untitled = 제목 없음
files-dialog-encoding-key = 인코딩(&C):
files-dialog-encoding = 인코딩
files-dialog-eol-key = 줄 끝 문자(&E):
files-dialog-eol = 줄 끝 문자
files-dialog-eol-none = 변환 안 함
files-dialog-bom = BOM 추가
files-dialog-charset-title = 인코딩 지정

## A file that another program changed

files-watch-reload-modified = 다시 불러오면 변경 내용이 사라집니다. 다시 불러오시겠습니까?
files-watch-reload = 다시 불러오시겠습니까?
files-watch-button-reload = 다시 불러오기(R)
files-watch-button-close = 이 메시지 닫기(C)
files-watch-button-auto-load = 앞으로 수정한 내용이 없으면 다시 불러오기(L)
files-watch-button-notify = 앞으로 알림 메시지만 표시(M)
files-watch-button-stop = 앞으로 파일 변경 감시 안 함(N)
files-watch-updated = ★파일 변경 { $time }

## Locking a file

files-lock-failed-read-write =
    { $path }
    '읽기/쓰기 금지' 모드로 잠글 수 없었습니다.
    현재 이 파일에는 파일 잠금이 적용되지 않습니다.
files-lock-failed-write =
    { $path }
    '덮어쓰기 금지' 모드로 잠글 수 없었습니다.
    현재 이 파일에는 파일 잠금이 적용되지 않습니다.
files-lock-line-write = 이 파일을 다른 프로세스가 덮어쓸 수 없도록 잠가 놓았습니다.
files-lock-line-read-write = 이 파일을 다른 프로세스가 읽거나 쓸 수 없도록 잠가 놓았습니다.
files-lock-line-none = 이 파일을 잠그지 않았습니다.

## The file property (STR_DLGFLPROP_...)

files-property-name = 파일 이름  { $path }
files-property-encoding = 인코딩  { $encoding }
files-property-encoding-bom = 인코딩  { $encoding } BOM 있음
files-property-eol = 줄 끝 문자  { $name }
files-property-lines = 실제 줄 수  { $count }줄
files-property-rows = 화면 줄 수  { $count }줄
files-property-view-mode = 보기 모드로 열려 있습니다.
files-property-modified = 변경되었습니다.
files-property-not-modified = 변경되지 않았습니다.
files-property-file-info = --파일 정보-----------------
files-property-attributes = 파일 특성{"  "}
files-property-attributes-read-only = 파일 특성  /읽기 전용
files-property-created = 만든 날짜  { $time }
files-property-updated = 수정한 날짜  { $time }
files-property-accessed = 액세스한 날짜  { $time }
files-property-size = 파일 크기  { $size }바이트
files-property-time = { $year }년 { $month }월 { $day }일 { $time }

## Keeping the documents that are not saved

files-unsaved-off = 저장하지 않은 문서를 보관하는 기능을 껐습니다.
files-unsaved-clear-question = 지금까지 보관한 내용(다음에 시작할 때 복원하기 위한 사본)을 삭제하시겠습니까?
files-unsaved-clear-delete = 삭제
files-unsaved-clear-keep = 남겨 두기
files-unsaved-copy-failed = 저장하지 않은 문서의 사본 중 쓰거나 삭제할 수 없는 것이 있습니다.
files-unsaved-locked = 실행 중인 다른 MATSU Editor가 사용하고 있어 저장하지 않은 문서를 보관하지 않습니다.
files-unsaved-no-folder = 저장하지 않은 문서를 보관할 폴더를 사용할 수 없습니다.
files-unsaved-clear-failed = 실행 중인 다른 MATSU Editor가 사용하고 있거나 폴더를 사용할 수 없어, 보관한 사본을 삭제하지 못했습니다.
files-unsaved-too-big = 크기가 커서 저장하지 않은 내용을 보관하지 않습니다.
files-unsaved-restored = 지난번에 저장하지 않은 문서 { $count }개를 복원했습니다.
files-unsaved-restored-changed = 그중 { $count }개는 디스크의 파일이 변경되었습니다.
files-unsaved-restored-rejected = { $count }개는 읽을 수 없어 rejected 폴더로 옮겼습니다.
files-unsaved-restored-separator = {" "}

## The status bar and the message boxes of a window

files-function-not-ready = 아직 사용할 수 없습니다: { $name }
files-no-file = 파일이 없어 사용할 수 없습니다
files-shell-unavailable = 이 환경에서는 사용할 수 없습니다: { $what }
files-shell-failed = 열 수 없었습니다: { $reason }
files-shell-tab-failed = 셸을 시작할 수 없습니다: { $reason }
files-settings-problems = matsu.ini: { $first }(그 밖에 { $count }건)
files-tag-jump-failed = 태그 점프할 수 없습니다
files-tag-jump-back-failed = 태그 점프 전 위치로 돌아갈 수 없습니다
files-reconvert-failed = 재변환할 수 없습니다: { $reason }
files-pane-macro-running = 매크로를 실행 중인 화면은 분할을 해제할 수 없습니다
files-no-profile-place = 프로필 목록을 저장할 위치가 없습니다
files-codes-character = 문자:

## The preview of a document in a tab

preview-caption = 미리 보기: { $title }
preview-header = { $format } 미리 보기: { $name }
preview-header-too-large = {" "}(크기가 커서 미리 볼 수 없습니다. { $max } MiB 이하의 파일만 표시합니다)
preview-header-cut = {" "}(크기가 커서 처음 { $size } KiB만 표시합니다)
preview-too-large = 크기가 커서 미리 볼 수 없습니다({ $max } MiB 이하의 파일만 표시합니다).

## Editing: the message boxes and the status bar

edit-copy-too-big = 선택 영역이 너무 커서({ $size } MB, 상한 { $max } MB) 복사할 수 없습니다. 범위를 줄여서 다시 시도하십시오.
edit-cut-too-big = 선택 영역이 너무 커서({ $size } MB, 상한 { $max } MB) 잘라낼 수 없습니다. 텍스트는 삭제되지 않았습니다. 범위를 줄여서 다시 시도하십시오.
edit-copy-html-long-line = 선택 영역에 너무 긴 줄({ $size } MB, 상한 { $max } MB)이 있어 색 정보가 포함된 HTML을 복사할 수 없습니다. 범위를 줄여서 다시 시도하십시오.
edit-sort-too-big = 대상 범위가 너무 커서({ $size } MB, 상한 { $max } MB) 정렬할 수 없습니다. 텍스트는 변경되지 않았습니다. 범위를 줄여서 다시 시도하십시오.
edit-merge-too-big = 대상 범위가 너무 커서({ $size } MB, 상한 { $max } MB) 중복 줄을 삭제할 수 없습니다. 텍스트는 변경되지 않았습니다. 범위를 줄여서 다시 시도하십시오.
edit-trim-too-big = 대상 범위가 너무 커서({ $size } MB, 상한 { $max } MB) 공백을 삭제할 수 없습니다. 텍스트는 변경되지 않았습니다. 범위를 줄여서 다시 시도하십시오.
edit-convert-too-big = 대상 범위가 너무 커서({ $size } MB, 상한 { $max } MB) 변환할 수 없습니다. 텍스트는 변경되지 않았습니다. 범위를 줄여서 다시 시도하십시오.
edit-merged = 중복된 줄 { $count }개를 삭제했습니다.
edit-nothing-to-merge = 삭제할 수 있는 연속된 중복 줄을 찾지 못했습니다.
edit-unindent-selection-only = ★내어쓰기는 텍스트를 선택한 경우에만 가능합니다

## The right-click menu of the help for keywords

keyhelp-copy = 키워드 설명을 클립보드에 복사
keyhelp-open = 키워드 사전 열기

## The header and the footer of a page, the title of a window

print-not-saved = (저장되지 않음)
print-preview-only = (인쇄 미리 보기에서만 사용할 수 있습니다)
print-no-printable-area = 페이지 설정 오류: 인쇄할 수 있는 영역이 없습니다
print-layout-stopped = 페이지 배치를 중지했습니다

## Read aloud by a screen reader, not drawn

a11y-editor = 텍스트 편집기
a11y-print-preview = 인쇄 미리 보기
a11y-separator = {", "}
a11y-checked = 선택됨
a11y-unavailable = 사용할 수 없음
