### The texts of アウトライン解析 (the pane, and the names, titles and remarks of the crate matsu-outline), DIFF差分表示,
### ファイル内容比較, 履歴とお気に入りの管理 and ファイルツリー設定.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## アウトライン解析: the pane

outline-button-settings = 설정(S)
outline-button-copy = 복사(C)
outline-check-ignore-blank = 빈 줄 무시(B)
outline-button-update = 새로 고침
outline-button-close = 닫기
outline-sort = 순서
outline-sort-default = 기본
outline-sort-default-desc = 기본(내림차순)
outline-sort-alphabetical = 알파벳순
outline-sort-alphabetical-desc = 알파벳순(내림차순)
outline-column-line = 행
outline-column-column = 열
outline-column-text = 텍스트
outline-column-function = 함수 이름

## アウトライン解析: the messages

outline-next-not-found = 아래쪽(↓)에서 함수를 찾지 못했습니다.
outline-prev-not-found = 위쪽(↑)에서 함수를 찾지 못했습니다.
outline-rule-regex-error =
    다음 정규식 규칙에서 오류가 발생했습니다.
    { $rule }
    { $reason }

## アウトライン解析: the titles

outline-title-c = C 함수 목록
outline-title-cpp = C++ 메서드 트리
outline-title-java = Java 메서드 트리
outline-title-perl = Perl 함수 목록
outline-title-visual-basic = Visual Basic 개요
outline-title-text = 텍스트 항목 트리
outline-title-wztxt = WZ 계층 텍스트
outline-title-python = Python 메서드 트리
outline-title-plsql = PL/SQL 함수 목록
outline-title-cobol = COBOL 개요
outline-title-asm = 어셈블러 개요
outline-title-bookmark = 책갈피
outline-title-rule-file = 규칙 파일
outline-title-erlang = Erlang 함수 목록

## アウトライン解析: the words in the names of the items

outline-name-def-pos = (정의 위치)
outline-name-unnamed = (이름 없음)
outline-name-undefined = (이름 미정)
outline-name-python-class = (클래스)
outline-name-no-title = (제목 없음)
outline-append-declare = (선언)
outline-append-class = (클래스)
outline-append-struct = (구조체)
outline-append-enum = (열거형)
outline-append-union = (공용체)
outline-append-namespace = (네임스페이스)
outline-append-interface = (인터페이스)
outline-append-global = (전역)

## アウトライン解析: the remarks

outline-remark-declaration = 선언
outline-remark-function-declaration = 함수 선언
outline-remark-procedure-declaration = 프로시저 선언
outline-remark-function = 함수
outline-remark-procedure = 프로시저
outline-remark-package-specification = ■패키지 명세
outline-remark-package-body = ■패키지 본문
outline-remark-label = 레이블
outline-vb-remark = { $kind }({ $access })
outline-vb-function = 함수
outline-vb-function-declaration = 함수 선언
outline-vb-procedure = 프로시저
outline-vb-procedure-declaration = 프로시저 선언
outline-vb-property-get = 속성 Get
outline-vb-property-get-declaration = 속성 Get 선언
outline-vb-property-let = 속성 Let
outline-vb-property-let-declaration = 속성 Let 선언
outline-vb-property-set = 속성 Set
outline-vb-property-set-declaration = 속성 Set 선언
outline-vb-constant = 상수
outline-vb-constant-declaration = 상수 선언
outline-vb-enum = 열거형
outline-vb-enum-declaration = 열거형 선언
outline-vb-type = 사용자 정의 형식
outline-vb-type-declaration = 사용자 정의 형식 선언
outline-vb-event = 이벤트
outline-vb-event-declaration = 이벤트 선언
outline-vb-private = Private
outline-vb-private-static = Static Private
outline-vb-friend = Friend
outline-vb-friend-static = Static Friend
outline-vb-public = Public
outline-vb-public-static = Static Public

## DIFF差分表示: the dialog

diff-title = DIFF 차이 표시
diff-own-file = 편집 중인 파일: { $file }
diff-compare-with = 비교할 파일
diff-external-file = 외부 파일 지정
diff-other-window = 편집 중인 다른 파일
diff-button-browse = 찾아보기(R)...
diff-check-case = 대/소문자 구분 안 함(C)
diff-check-space = 공백 무시(W)
diff-check-space-change = 공백 변경 무시(B)
diff-check-blank-lines = 빈 줄 무시(L)
diff-check-tab-space = 탭을 공백으로 변환(T)
diff-own-is = 편집 중인 파일이...
diff-radio-new = 새 파일(N)
diff-radio-old = 이전 파일(D)
diff-jump = 다음(이전) 차이로 이동할 때
diff-check-notify = 찾지 못하면 메시지 표시(M)
diff-check-wrap = 처음(끝)부터 다시 검색(Z)
diff-check-notify-none = DIFF 차이가 없으면 메시지 표시

## DIFF差分表示: the messages

diff-failed =
    차이 비교 명령을 실행하지 못했습니다.

    { $reason }
diff-file-not-found =
    차이 비교 명령을 실행하지 못했습니다.

    비교할 파일을 찾을 수 없습니다.
diff-binary-file = DIFF로 비교하려는 파일은 이진 파일입니다.
diff-no-difference = DIFF 차이를 찾지 못했습니다.
diff-next-not-found = 아래쪽(↓)에서 차이를 찾지 못했습니다.
diff-prev-not-found = 위쪽(↑)에서 차이를 찾지 못했습니다.

## ファイル内容比較

diff-compare-title = 파일 내용 비교
diff-compare-list = 비교할 상대 파일
diff-compare-check-tile = 좌우로 나란히 표시(T)
diff-compare-no-difference = 다른 부분을 찾지 못했습니다.
diff-compare-found-difference = 다른 부분을 찾았습니다.

## 履歴とお気に入りの管理: the dialog

history-title = 기록 및 즐겨찾기 관리
history-tab-files = 파일
history-tab-folders = 폴더
history-tab-except = 파일/폴더 제외
history-tab-search = 찾기
history-tab-replace = 바꾸기
history-tab-grep-file = GREP 파일
history-tab-grep-folder = GREP 폴더
history-tab-command = 명령
history-tab-cur-dir = 현재 디렉터리
history-column-favorite = 즐겨찾기
history-hidden = (숨김)
history-button-add = 추가(I)
history-delete = 삭제:
history-button-all = 모두(A)
history-button-non-favorites = 즐겨찾기 이외(F)
history-button-missing = 존재하지 않는 항목(N)
history-button-selected = 선택한 항목(D)
history-button-close = 닫기(C)
history-menu-edit = 편집
history-menu-add = 새로 추가
history-menu-add-except = 제외 목록에 추가
history-menu-delete-all = 모두 삭제
history-menu-delete-non-favorites = 즐겨찾기 이외 삭제
history-menu-delete-missing = 존재하지 않는 항목 삭제
history-menu-delete-selected = 선택한 항목 삭제
history-add-title = 추가
history-add-message = 추가할 문자열을 입력하십시오.
history-edit-title = 편집
history-edit-message = 편집할 문자열을 입력하십시오.

## 履歴とお気に入りの管理: the messages

history-confirm-all-files =
    최근에 사용한 파일 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-folders =
    최근에 사용한 폴더 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-except =
    최근에 사용한 파일/폴더 제외 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-search =
    최근에 사용한 검색 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-replace =
    최근에 사용한 바꾸기 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-grep-file =
    최근에 사용한 GREP 파일 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-grep-folder =
    최근에 사용한 GREP 폴더 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-command =
    최근에 사용한 명령 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-all-cur-dir =
    최근에 사용한 현재 디렉터리 기록을 모두 삭제합니다.
    삭제하시겠습니까?
    {""}
history-confirm-non-favorites-files =
    최근에 사용한 파일 기록에서 즐겨찾기 이외의 항목을 삭제합니다.
    삭제하시겠습니까?
history-confirm-non-favorites-folders =
    최근에 사용한 폴더 기록에서 즐겨찾기 이외의 항목을 삭제합니다.
    삭제하시겠습니까?
history-confirm-missing-files =
    최근에 사용한 파일 기록에서 존재하지 않는 경로를 삭제합니다.
    삭제하시겠습니까?
history-confirm-missing-folders =
    최근에 사용한 폴더 기록에서 존재하지 않는 경로를 삭제합니다.
    삭제하시겠습니까?
history-confirm-missing-grep-folder =
    최근에 사용한 GREP 폴더 기록에서 존재하지 않는 경로를 삭제합니다.
    삭제하시겠습니까?
history-confirm-missing-cur-dir =
    최근에 사용한 현재 디렉터리 기록에서 존재하지 않는 경로를 삭제합니다.
    삭제하시겠습니까?
history-refreshed = 기록({ $lists })이 업데이트되어 편집 중이던 정보를 버리고 목록을 다시 표시했습니다.
history-separator = {", "}
history-except-full = 제외 목록이 가득 차서 추가할 수 없었습니다.
history-code-change-question =
    { $path }

    이 파일을 { $new } 인코딩으로 열려고 하지만, 지난번에는 이와 다른 { $old } 인코딩으로 열었습니다.
    지난번과 같은 인코딩을 사용하시겠습니까?

    • [예(Y)] = { $old }
    • [아니요(N)] = { $new }
    {""}

## ファイルツリー設定: the dialog

filetree-title = 파일 트리 설정
filetree-from-common = 설정: 공통 설정
filetree-from-common-file = 설정: 공통 설정+파일
filetree-from-type = 설정: 파일 형식별 설정
filetree-from-type-file = 설정: 파일 형식별 설정+파일
filetree-from-file = 설정: { $path }
filetree-check-load-ini = 각 폴더의 설정 불러오기(&I)
filetree-default-ini = 기본 설정 파일 이름(&J)
filetree-button-load = 불러오기(&V)
filetree-group-kind = 종류
filetree-radio-file = 파일(&F)
filetree-radio-folder = 폴더(&2)
filetree-path = 경로(&T)
filetree-label = 레이블(&E)
filetree-file = 파일(&K)
filetree-group-hide = 표시하지 않을 특성
filetree-check-hidden = 숨김 파일(&W)
filetree-check-read-only = 읽기 전용(&Z)
filetree-check-system = 시스템 파일(&S)
filetree-button-delete = 삭제(&4)
filetree-button-insert-above = 위에 삽입(&Q)
filetree-button-insert-below = 아래에 삽입(&A)
filetree-button-update = 업데이트(&P)
filetree-button-add-files = 파일 삽입(&C)...
filetree-button-replace = 경로 일괄 바꾸기(&N)...
filetree-button-import = 가져오기(&M)
filetree-button-export = 내보내기(&Y)
filetree-button-cancel = 취소(&X)
filetree-button-help = 도움말(&H)
filetree-menu-root = INI 루트(I)
filetree-menu-documents = 내 문서(Y)
filetree-menu-music = 내 음악(M)
filetree-menu-videos = 내 비디오(V)
filetree-menu-desktop = 바탕 화면(D)
filetree-menu-data = matsu 데이터(A)
filetree-current-folder = <현재 폴더>

## ファイルツリー設定: the messages

filetree-delete-question =
    선택한 항목을 하위 항목과 함께 삭제합니다.
    삭제하시겠습니까?
filetree-replace-title = 문자열을 지정하십시오.
filetree-replace-from = 바꿀 경로를 지정하십시오
filetree-replace-to = 새로 넣을 문자열을 지정하십시오

## Texts of MATSU Editor

outline-pane-name = 개요
outline-remember-name = 위치와 크기 기억
outline-column-remark-name = 비고
outline-row-name = { $line }줄 { $column }열 { $text }
outline-analyzing = 분석 중...
outline-huge-file = 매우 큰 파일이므로 개요 분석을 사용할 수 없습니다
outline-plugin-unavailable = 이 개요의 플러그인은 지금 사용할 수 없습니다(사용 안 함으로 설정되었거나 등록되어 있지 않습니다)
outline-no-settings-folder = 설정 파일의 위치를 알 수 없습니다
outline-unify-question =
    현재 화면의 도킹 위치 정보를 모든 공통 설정과 파일 형식별 설정에 복사하여 통일합니다.
    (현재 열려 있는 다른 화면의 상태도 통일합니다.)
    {""}
diff-still-scanning =
    { $what ->
        [own-window] 이 창의 텍스트는
        [other-window] 비교할 상대 텍스트는
       *[other-file] 비교할 상대 파일은
    } 아직 줄 바꿈 위치를 찾는 중이므로 DIFF로 비교할 수 없습니다. 다 찾은 후에 다시 시도하십시오.
diff-too-big =
    { $what ->
        [own-window] 이 창의 텍스트가
        [other-window] 비교할 상대 텍스트가
       *[other-file] 비교할 상대 파일이
    } 너무 커서({ $size } MB, 상한 { $limit } MB) DIFF로 비교할 수 없습니다. 차이를 구하려면 양쪽 텍스트 전체를 메모리에 읽어 들여야 합니다.
diff-text-changed = DIFF를 실행하는 동안 문서가 변경되어 차이를 표시하지 않았습니다
diff-compare-own-file = 원본 파일: { $file }
diff-compare-list-name = 비교할 상대 파일
diff-compare-scanning = 아직 줄 바꿈 위치를 찾는 중인 창이 있어 비교할 수 없습니다. 다 찾은 후에 다시 시도하십시오.
diff-compare-failed = 비교할 수 없었습니다: { $reason }
history-tabs-name = 대상
history-list-name = 목록
history-favorite-name = 즐겨찾기: { $text }
history-button-add-except = 제외 목록에 추가(X)
filetree-default-ini-browse-name = 기본 설정 파일 이름 찾아보기
filetree-path-browse-name = 경로 찾아보기
filetree-path-menu-name = 경로에 넣기
filetree-browse-title = 검색할 폴더를 선택하십시오
filetree-cannot-write =
    설정 파일에 쓰지 못했습니다.

    { $path }
filetree-too-many = 최대 개수({ $max })를 초과하여 나머지를 버렸습니다
