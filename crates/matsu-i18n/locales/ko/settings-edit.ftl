### The texts of these pages of the common settings: 編集, ファイル, ファイル名表示, バックアップ, 書式, 検索,
### キー割り当て, 強調キーワード, 支援.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## 編集 (the dialog IDD_PROP_EDIT)

settings-edit-group-copy = 복사
settings-edit-add-crlf-when-copy = 자동 줄 바꿈 위치에 줄 바꿈 문자를 넣어 복사(&C)
settings-edit-copy-and-disable-selection = 복사한 후 선택 해제(&R)
settings-edit-enable-no-select-copy = 선택하지 않아도 복사 가능(&E)
settings-edit-enable-line-mode-paste = 줄 단위 붙여넣기 사용(&L)
settings-edit-convert-eol-paste = 줄 끝 문자를 변환하여 붙여넣기(&P)
settings-edit-group-drag-drop = 끌어서 놓기
settings-edit-use-ole-drag-drop = 끌어서 놓기로 편집(&D)
settings-edit-use-ole-drop-source = 여기에서 텍스트를 끌어낼 수 있음(&S)
settings-edit-group-overwrite = 겹쳐쓰기 모드
settings-edit-not-overwrite-crlf = 줄 끝 문자는 겹쳐쓰지 않음(&N)
settings-edit-overwrite-fix-mode = 문자 너비에 맞춰 공백 조정(&F)
settings-edit-overwrite-box-delete = 사각형 입력 시 선택 영역 삭제(&G)
settings-edit-group-clickable-url = 클릭할 수 있는 URL
settings-edit-select-clicked-url = 클릭하면 URL 선택(&U)
settings-edit-group-open-dialog-dir = 파일 대화 상자의 시작 폴더
settings-edit-open-dialog-dir-current = 현재 폴더(&U)
settings-edit-open-dialog-dir-recent = 최근에 사용한 폴더(&M)
settings-edit-open-dialog-dir-selected = 지정한 폴더(&F)
settings-edit-open-dialog-sel-dir-browse = ...
settings-edit-open-dialog-sel-dir-title = 파일 대화 상자의 시작 폴더 선택
settings-edit-vista-style-file-dialog = Vista 스타일 파일 대화 상자(&I)
settings-edit-group-other = 기타
settings-edit-enable-ext-eol = 줄 끝 문자 NEL, PS, LS 사용(&O)
settings-edit-box-select-lock = 사각형 선택 중 커서를 이동할 때 선택 잠금(&B)

## ファイル (the dialog IDD_PROP_FILE)

settings-file-group-share = 파일 잠금
settings-file-share-mode = 파일 잠금(&H)
settings-file-share-mode-none = 안 함
settings-file-share-mode-deny-write = 덮어쓰기 금지
settings-file-share-mode-deny-read-write = 읽기/쓰기 금지
settings-file-check-file-time-stamp = 파일 변경 감시(&W)
settings-file-autoload-delay = 자동 불러오기 지연(&A)
settings-file-uneditable-if-unwritable = 덮어쓰기 금지를 감지하면 편집 금지(&N)
settings-file-group-save = 파일 저장
settings-file-enable-unmodified-overwrite = 변경하지 않았어도 덮어쓰기(&S)
settings-file-auto-save = 자동으로 저장(&U)
settings-file-auto-save-interval-before = 간격(&I)
settings-file-auto-save-interval-after = 분마다
settings-file-group-no-filter-save = '다른 이름으로 저장'에서 파일 형식이 [사용자 지정]일 때의 파일 목록 표시
settings-file-no-filter-save-new = 새 문서를 저장할 때 모든 파일 표시(&O)
settings-file-no-filter-save-file = 새 문서가 아닌 파일을 저장할 때 모든 파일 표시(&F)
settings-file-group-open = 파일 열기
settings-file-drop-file-and-close = 파일을 끌어다 놓으면 '닫고 열기'로 처리(&L)
settings-file-drop-file-and-close-note = ←주의: 끌어다 놓은 파일 중 첫 번째만 열림
settings-file-drop-file-num-max-before = 파일을 한 번에 최대(&M)
settings-file-drop-file-num-max-after = 개까지 놓을 수 있음
settings-file-restore-cur-position = 파일을 열 때 커서 위치 복원(&C)
settings-file-restore-bookmarks = 파일을 열 때 책갈피 복원(&B)
settings-file-auto-mime-decode = 파일을 열 때 MIME으로 인코딩된 헤더 디코딩(&D)
settings-file-query-if-code-change = 지난번과 인코딩이 다르면 묻기(&Q)
settings-file-alert-if-file-not-exist = 열려는 파일이 존재하지 않으면 경고(&E)
settings-file-alert-if-large-file = 열려는 파일이 크면 경고(&T)
settings-file-alert-file-size-after = MB부터

## ファイル名表示 (the dialog IDD_PROP_FNAME)

settings-file-name-short-path = 긴 경로 줄여서 표시(&L)
settings-file-name-short-path-max-width = 문자 수(&N)
settings-file-name-group-list = 파일 이름 간단히 표시(&I)
settings-file-name-list-from-title = 바꾸기 전
settings-file-name-list-to-title = 바꾼 후
settings-file-name-list-from = 바꾸기 전(&F)
settings-file-name-list-to = 바꾼 후(&R)
settings-file-name-list-full = 더 이상 등록할 수 없습니다.

## バックアップ (the dialog IDD_PROP_BACKUP)

settings-backup-group = 백업 만들기
settings-backup-on = 저장할 때 백업 만들기(&K)
settings-backup-advanced = 상세 설정(&A)
settings-backup-type-bak = 확장명을 .bak으로 변경(1세대)(&B)
settings-backup-type-numbered = 확장명을 일련번호(.b00~b98)로 변경(&G)
settings-backup-retain-ext = 원래 확장명 유지(&R)
settings-backup-generations = 보관할 세대 수(1-99)(&N)
settings-backup-type-date = 파일 이름 뒤에 저장할 때의 날짜와 시간 추가(&E)
settings-backup-type-previous-date = 파일 이름 뒤에 지난번 저장 때의 날짜와 시간 추가(&U)
settings-backup-year = 연도(&Y)
settings-backup-month = 월(&M)
settings-backup-day = 일(&D)
settings-backup-hour = 시(&H)
settings-backup-min = 분(&I)
settings-backup-sec = 초(&S)
settings-backup-advanced-help =
    상세 설정
    $x: x단계 위의 폴더 이름(0-9)
    {"*"}: 확장명

    %Y/%m/%d: 연월일, %y: 연도(2자리)
    %H:%M:%S: 시분초
    %%: '%' 기호
settings-backup-advanced-type-now = 저장할 때의 날짜와 시간 사용
settings-backup-advanced-type-previous = 파일을 마지막으로 수정한 날짜와 시간 사용
settings-backup-folder-on = 지정한 폴더에 만들기(&P)
settings-backup-folder-removable = 이동식 미디어만(&L)
settings-backup-folder = 폴더 이름(&F)
settings-backup-folder-browse = &...
settings-backup-dust-box = 백업 파일을 휴지통에 넣기(&X)
settings-backup-dialog = 만들기 전에 확인(&V)

## 書式 (the dialog IDD_PROP_FORMAT)

settings-format-group-date = 날짜 형식
settings-format-date-standard = 표준(&S)
settings-format-date-custom = 사용자 지정(&C)
settings-format-date = &D:
settings-format-group-time = 시간 형식
settings-format-time-standard = 표준(&N)
settings-format-time-custom = 사용자 지정(&U)
settings-format-time = &T:
settings-format-group-heading-marks = 제목 기호(&R)
settings-format-group-quote-string = 인용 부호(&Q)

## 検索 (the dialog IDD_PROP_GREP)

settings-search-group-search = 찾기/바꾸기/Grep
settings-search-caret-text-for-search = 커서 위치의 문자열을 기본 검색 문자열로 사용(&C)
settings-search-inherit-key-other-view = 다음/이전 찾기에서 다른 보기의 변경된 검색 조건 이어받기(&I)
settings-search-regexp-lib = 정규식 라이브러리 지정(&L)
settings-search-group-grep = Grep
settings-search-grep-exit-confirm = Grep 모드에서 저장할지 확인(&V)
settings-search-grep-real-time = 실시간으로 표시(&R)
settings-search-group-grep-tag-jump = Grep 결과에서 태그 점프
settings-search-gtjw-return = Enter 키로 태그 점프(&E)
settings-search-gtjw-ldblclk = 두 번 클릭으로 태그 점프(&W)
settings-search-group-tag-jump = 태그 점프
settings-search-tag-jump-mode = 태그 파일 검색(&T):
settings-search-tag-jump-mode-keyword = 키워드로 태그 파일 검색(&K):
settings-search-tag-jump-mode-first = 다음 파일을 검색하지 않음
settings-search-tag-jump-mode-hit = 찾으면 다음 파일을 검색하지 않음
settings-search-tag-jump-mode-exact = 완전히 일치하면 다음 파일을 검색하지 않음
settings-search-tag-jump-mode-all = 다음 파일을 검색함

## キー割り当て (the dialog IDD_PROP_KEYBIND)

settings-keys-kind = 종류(&K)
settings-keys-functions = 기능(&F)
settings-keys-assigned = 기능에 할당된 키(&G)
settings-keys-shift = Shift(&S)
settings-keys-ctrl = Ctrl(&C)
settings-keys-alt = Alt(&L)
settings-keys-assign = 할당(&B)
settings-keys-release = 해제(&R)
settings-keys-import = 가져오기(&I)...
settings-keys-export = 내보내기(&X)...
settings-keys-keys = 키(&Y)
settings-keys-key-function = 키에 할당된 기능
settings-keys-unassigned = 할당 안 됨
settings-keys-wrong-format =
    키 설정 파일의 형식이 다릅니다.

    { $path }

## 強調キーワード (the dialog IDD_PROP_KEYWORD)

settings-keyword-set = 세트 이름
settings-keyword-add-set = 세트 추가(&M)
settings-keyword-rename-set = 변경(&H)
settings-keyword-delete-set = 세트 삭제(&R)...
settings-keyword-group-words = 강조 키워드(&K)
settings-keyword-info = (최대 { $max }자, 등록 수 { $count }, 남은 자리 { $free }개)
settings-keyword-edit-word = 편집(&E)
settings-keyword-case = 대/소문자 구분(&C)
settings-keyword-clean = 정리(&O)
settings-keyword-import = 가져오기(&I)...
settings-keyword-export = 내보내기(&X)...
settings-keyword-sets-full =
    세트는 { $count }개까지만 등록할 수 있습니다.
    {""}
settings-keyword-words-full =
    등록된 키워드 수가 상한에 도달했습니다.
    {""}
settings-keyword-clean-question = 현재 설정에서 강조 키워드로 표시할 수 없는 키워드를 삭제하시겠습니까?
settings-keyword-import-full = 키워드 수가 상한에 도달하여 일부 키워드를 추가할 수 없었습니다.
settings-keyword-delete-set-question =
    '{ $name }' 세트를 삭제합니다.
    삭제하시겠습니까?
    삭제하려는 세트는 아래의 파일 형식에 할당되어 있습니다.
    삭제한 세트는 더 이상 적용되지 않습니다.

    { $types }

## 支援 (the dialog IDD_PROP_HELPER)

settings-support-group-hokan = 자동 완성 기능
settings-support-hokan-keys = 후보 확정 키
settings-support-hokan-return = Enter(&E)
settings-support-hokan-tab = Tab(&T)
settings-support-hokan-right = →(&R)
settings-support-group-ext-help = 외부 도움말 설정(&L)
settings-support-ext-help-ref = (&1)...
settings-support-group-ext-html-help = 외부 HTML 도움말 설정(&P)
settings-support-ext-html-help-ref = (&2)...
settings-support-html-help-single = 뷰어를 여러 개 실행하지 않음(&N)
settings-support-group-key-help = 키워드 도움말
settings-support-font-button = 글꼴(&F)...
settings-support-group-migemo = Migemo 설정
settings-support-migemo-dll = DLL(&M)
settings-support-migemo-dll-ref = (&3)...
settings-support-migemo-dict = 사전(&I)
settings-support-migemo-dict-ref = (&4)...
settings-support-migemo-dict-title = 사전 폴더를 선택하십시오

## Texts of MATSU Editor

settings-file-keep-unsaved = 저장하지 않은 문서를 보관했다가 다음에 시작할 때 복원(&K)
settings-file-keep-unsaved-no-ask = 종료할 때 저장할지 묻지 않음(&Z)
settings-file-huge-file-size-mb-after = MB 이상의 파일은 범위별로 읽어서 열기(&H)
settings-backup-folder-title = 백업을 만들 폴더 선택
settings-keys-import-title = 키 할당 가져오기
settings-keys-import-button = 가져오기
settings-keys-export-title = 키 할당 내보내기
settings-keys-export-button = 저장
settings-keys-unusable-mouse = MATSU Editor에서는 이 조작에 기능을 할당해도 적용되지 않습니다.
settings-keys-unusable-pc98 = PC-98 키보드에 있는 키이므로 MATSU Editor에서는 누를 수 없습니다.
settings-keyword-name = 세트 이름 입력(&N)
settings-keyword-word = 키워드 입력(&W)
settings-keyword-import-title = 키워드 가져오기
settings-keyword-export-title = 키워드 내보내기
settings-keyword-export-button = 저장
settings-keyword-changed-elsewhere =
    이 대화 상자를 연 후에 강조 키워드 세트가 다른 곳에서 변경되어 세트를 저장하지 않았습니다.
    대화 상자를 다시 여십시오.
settings-support-ext-help-title = 외부 도움말 파일 선택
settings-support-ext-html-help-title = 외부 HTML 도움말 파일 선택
settings-support-migemo-dll-title = Migemo 라이브러리 선택
settings-edit-open-dialog-sel-dir-name = 지정한 폴더
settings-edit-open-dialog-sel-dir-browse-name = 지정할 폴더 찾아보기
settings-file-alert-file-size-name = 경고할 파일 크기(MB)
settings-file-huge-file-size-mb-name = 범위별로 읽을 파일 크기(MB)
settings-file-name-list-name = 파일 이름 간단히 표시
settings-backup-file-name = 상세 설정의 형식
settings-backup-folder-browse-name = 백업 폴더 찾아보기
settings-format-heading-marks-name = 제목 기호
settings-format-quote-string-name = 인용 부호
settings-support-ext-help-name = 외부 도움말 설정
settings-support-ext-help-ref-name = 외부 도움말 파일 찾아보기
settings-support-ext-html-help-name = 외부 HTML 도움말 설정
settings-support-ext-html-help-ref-name = 외부 HTML 도움말 파일 찾아보기
settings-support-migemo-dll-ref-name = DLL 찾아보기
settings-support-migemo-dict-ref-name = 사전 찾아보기
