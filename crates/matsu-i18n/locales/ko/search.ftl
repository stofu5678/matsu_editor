### The texts of the search, of Grep and of the tag jump: the dialogs, the messages, and the result of Grep.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## The dialogs 検索, 置換 and 指定行へジャンプ

search-find-title = 찾기
search-replace-title = 바꾸기
search-jump-title = 지정한 줄로 이동
search-whole-word = 단어 단위로 찾기(W)
search-match-case = 대/소문자 구분(C)
search-regex = 정규식(E)
search-notify-not-found = 찾지 못하면 메시지 표시(M)
search-wrap = 처음(끝)부터 다시 검색(Z)
search-auto-close-find = 찾기 대화 상자 자동으로 닫기(L)
search-auto-close-replace = 바꾸기 대화 상자 자동으로 닫기(L)
search-consecutive = '모두 바꾸기' 실행 시 '바꾸기' 반복(I)
search-target = 바꿀 대상
search-target-match = 선택한 문자(0)
search-target-before = 선택한 문자 앞에 삽입(1)
search-target-after = 선택한 문자 뒤에 추가(2)
search-target-line = 줄 삭제(3)
search-area = 범위
search-area-selection = 선택 영역(S)
search-area-all = 파일 전체(O)
search-prev = 위로 찾기(U)
search-next = 아래로 찾기(D)
search-mark = 일치하는 줄에 책갈피(B)
search-replace-one = 바꾸기(R)
search-replace-all = 모두 바꾸기(A)
search-before = 찾을 내용(N)
search-after = 바꿀 내용(P)
search-line = 줄 번호(N)
search-unit-rows = 화면 줄 기준의 줄 번호(R)
search-unit-lines = 실제 줄 기준의 줄 번호(W)

## Messages of the search

search-no-pattern = 찾을 내용을 지정하십시오.
search-no-replace-pattern = 찾을 내용을 지정하십시오.
search-replaced-to-end = 끝까지 바꾸었습니다.
search-replaced-count = { $count }곳을 바꾸었습니다.
search-regex-error-title = 정규식 오류
search-regex-error =
    정규식 구문에 오류가 있습니다.
    자세한 내용: { $reason }
search-wrapped-next = ▼처음부터 다시 검색했습니다
search-wrapped-prev = ▲끝부터 다시 검색했습니다
search-not-found-next = ▽찾지 못했습니다
search-not-found-prev = △찾지 못했습니다
search-not-found-box-next = 아래쪽(↓)에서 '{ $text }' 문자열을 하나도 찾지 못했습니다.
search-not-found-box-prev = 위쪽(↑)에서 '{ $text }' 문자열을 하나도 찾지 못했습니다.
search-bookmark-not-found-next = 아래쪽(↓)에서 책갈피를 찾지 못했습니다.
search-bookmark-not-found-prev = 위쪽(↑)에서 책갈피를 찾지 못했습니다.
search-modified-line-not-found-next = 아래쪽(↓)에서 변경된 줄을 찾지 못했습니다.
search-modified-line-not-found-prev = 위쪽(↑)에서 변경된 줄을 찾지 못했습니다.
search-isearch-not-found = (찾지 못했습니다)
search-migemo-no-library = MIGEMO.DLL을 사용할 수 없습니다.
search-migemo-no-dictionary = MIGEMO를 사용할 수 없습니다.

## The dialogs Grep and Grep置換

grep-replace-title = Grep 바꾸기
grep-key = 조건(N)
grep-before = 찾을 내용(N)
grep-after = 바꿀 내용(Z)
grep-file = 파일(I)
grep-folder = 폴더(L)
grep-exclude-file = 제외할 파일(J)
grep-exclude-folder = 제외할 폴더(K)
grep-browse = 찾아보기(O)
grep-up = 위로(U)
grep-current-folder = 현재 폴더(G)
grep-this-text = 편집 중인 텍스트에서 검색(M)
grep-this-document = (현재 문서)
grep-sub-folder = 하위 폴더에서도 검색(S)
grep-match-case = 대/소문자 구분(C)
grep-whole-word = 단어 단위로 찾기(W)
grep-regex = 정규식(E)
grep-except-regex = 제외할 파일을 정규식으로 지정(Q)
grep-default-folder = 폴더의 초깃값을 현재 폴더로 지정(D)
grep-paste = 클립보드의 내용으로 바꾸기(V)
grep-backup = 백업 만들기(B)
grep-output = 결과 출력
grep-output-line = 일치하는 줄(1)
grep-output-part = 일치하는 부분(2)
grep-output-no-hit = 일치하지 않는 줄(3)
grep-format = 출력 형식
grep-format-normal = 일반(4)
grep-format-per-file = 파일별(5)
grep-format-result-only = 결과만(6)
grep-file-only = 파일마다 처음 일치하는 항목만 검색(7)
grep-separate-folder = 폴더별로 표시(8)
grep-base-folder = 기준 폴더 표시(9)
grep-charset = 인코딩(A)
grep-charset-auto = 자동 선택
grep-find = 찾기(F)
grep-replace = 바꾸기(R)
grep-browse-title = 검색할 폴더를 선택하십시오
grep-real-time = 실시간 표시

## Messages of Grep

grep-error-no-pattern = 찾을 내용을 지정하십시오.
grep-error-no-clipboard = 클립보드에 사용할 수 있는 데이터가 없습니다!
grep-error-quotes = '파일', '제외할 파일', '제외할 폴더'에 입력한 내용은 큰따옴표로 올바르게 묶으십시오.
grep-error-no-folder = 검색할 폴더를 지정하십시오.
grep-error-folder = 검색할 폴더가 올바르지 않습니다.
grep-error-wildcard = '파일'에 지정한 경로의 폴더 부분에는 와일드카드를 사용할 수 없습니다
grep-error-full-path = '파일'에는 전체 경로를 사용할 수 없습니다
grep-error-exclude-regex =
    '제외할 파일'에 입력한 정규식이 올바르지 않습니다.
    { $pattern }
    { $reason }
grep-macro-no-key = Grep 패턴이 지정되지 않았습니다.
grep-macro-no-replacement = Grep에서 바꿀 내용이 지정되지 않았습니다.
grep-macro-no-file = 파일 종류가 지정되지 않았습니다.
grep-macro-no-folder = 검색할 폴더가 지정되지 않았습니다.

## The result of Grep, which is a text in a window of its own
##
## The headings of the first lines: with the blanks at the end, each is 14 columns wide in a monospaced font. In the
## first one, two of them are the □ that the program writes before it.

grep-result-condition = 검색 조건{"   "}
grep-result-file-search = <파일 검색>
grep-result-replace-to = 바꿀 내용{"     "}
grep-result-paste = (클립보드에서 붙여넣기)
grep-result-target = 검색 대상{"     "}
grep-result-folder = 폴더{"          "}
grep-result-exclude-file = 제외할 파일{"   "}
grep-result-exclude-folder = 제외할 폴더{"   "}
grep-result-sub-folder-yes = (하위 폴더도 검색)
grep-result-sub-folder-no = (하위 폴더는 검색하지 않음)
grep-result-except-regex = (제외할 파일은 정규식으로 지정)
grep-result-whole-word = (단어 단위로 찾기)
grep-result-case-yes = (대/소문자 구분함)
grep-result-case-no = (대/소문자 구분 안 함)
grep-result-regex = (정규식: { $version })
grep-result-charset-auto = (인코딩 자동 감지)
grep-result-charset = (인코딩: { $name })
grep-result-lines = (일치하는 줄 출력)
grep-result-no-hit-lines = (일치하지 않는 줄 출력)
grep-result-first-part = (각 줄에서 처음 일치하는 부분만 출력)
grep-result-parts = (일치하는 부분만 출력)
grep-result-file-only = (파일마다 처음 일치하는 항목만 검색)
grep-result-suspended = 중지했습니다.
grep-result-count = { $hits }개를 찾았습니다.
grep-result-replace-count = { $count }개를 바꾸었습니다.
grep-result-delete-failed = 파일을 삭제하지 못했습니다. [{ $path }]
grep-result-replace-failed = 파일을 교체하지 못했습니다. [{ $path }]
grep-result-write-failed = 파일에 쓰지 못했습니다. [{ $path }]
grep-result-read-failed = 파일을 읽는 중에 오류가 발생했습니다. [{ $path }]

## The dialog of the tag jump

tags-list-title-direct = 바로 태그 점프 목록
tags-list-keyword-label = 키워드(K)
tags-list-searching = 키워드 검색 중...
tags-list-ignore-case = 대/소문자 구분 안 함(F)
tags-list-partial = 문자열 중간에서도 일치(A)
tags-list-previous = 이전(P)
tags-list-next = 다음(N)
tags-list-jump = 이동(J)
tags-list-column-keyword = 키워드
tags-list-column-depth = 단계
tags-list-column-line = 줄 번호
tags-list-column-kind = 종류
tags-list-column-file = 파일 이름
tags-list-column-note = 비고
tags-list-notice = (알림)
tags-list-not-found = (후보를 찾지 못했습니다)

## The dialog タグファイルの作成

tags-make-title = 태그 파일 만들기
tags-make-folder = 태그를 만들 폴더
tags-make-up = 위로(B)
tags-make-recursive = 하위 폴더도 대상으로 함
tags-make-command-line = 명령줄 옵션
tags-make-create = 만들기(O)
tags-make-running = 태그 파일을 만드는 중입니다.
tags-make-finished = 태그 파일을 다 만들었습니다.
tags-make-failed =
    태그 만들기 명령을 실행하지 못했습니다.

    { $detail }

## Texts of MATSU Editor in the same dialogs

search-close = 닫기(X)
search-text-hint = 찾을 문자열
search-replacement-hint = 바꿀 문자열
search-line-hint = 줄 번호
search-find-name = 찾을 문자열
search-find-history = 찾을 문자열 기록
search-before-name = 찾을 내용
search-before-history = 찾을 내용 기록
search-after-name = 바꿀 내용
search-after-history = 바꿀 내용 기록
search-line-name = 줄 번호
search-failed = 검색하지 못했습니다: { $reason }
search-replace-failed = 바꾸지 못했습니다: { $reason }
search-no-start-position = 검색 시작 위치가 아직 없습니다
search-migemo-dictionary-path = MIGEMO 사전 경로에 시스템 인코딩으로 표현할 수 없는 문자가 있습니다.
grep-key-hint = 찾을 문자열(비우면 파일 이름만 찾음)
grep-folder-hint = 검색할 폴더
grep-exclude-file-hint = 제외할 파일
grep-exclude-folder-hint = 제외할 폴더
grep-replacement-hint = 바꿀 문자열
grep-key-name = 조건
grep-key-history = 조건 기록
grep-file-name = 파일
grep-file-history = 파일 기록
grep-folder-name = 폴더
grep-folder-history = 폴더 기록
grep-exclude-file-name = 제외할 파일
grep-exclude-file-history = 제외할 파일 기록
grep-exclude-folder-name = 제외할 폴더
grep-exclude-folder-history = 제외할 폴더 기록
grep-after-name = 바꿀 내용
grep-after-history = 바꿀 내용 기록
grep-progress = Grep 실행 중  { $hits }개  { $file }
grep-stop = 중지
grep-no-result-window = Grep 결과 창을 열지 못했습니다: { $reason }
grep-result-not-written = Grep 결과를 쓰지 못했습니다
grep-text-changed = 검색하는 동안 편집 중인 텍스트가 변경되어 바꾸지 않았습니다. 다시 실행하십시오.
grep-error-scanning = 편집 중인 매우 큰 파일을 아직 읽는 중이므로 Grep 바꾸기를 할 수 없습니다.
grep-result-changed = 바꾸는 중에 파일이 변경되어 바꾸기를 건너뛰었습니다. [{ $path }]
grep-result-no-temp = 폴더에 임시 파일을 만들 수 없어 바꾸지 않았습니다. [{ $path }]
grep-result-links = 하드 링크로 연결된 다른 이름의 파일에는 이전 내용이 그대로 남아 있습니다. [{ $path }]
grep-result-attributes = 만든 날짜와 시간, 명명된 스트림, ACL은 유지하지 못했습니다. [{ $path }]
grep-result-leftover = 임시 사본을 삭제하지 못했습니다: { $left } [{ $path }]
grep-result-line-too-long = { $line }번째 줄이 너무 길어({ $size } MB, 상한 { $limit } MB) 검색하지 않았습니다. [{ $path }]
grep-result-line-too-long-kept = { $line }번째 줄이 너무 길어({ $size } MB, 상한 { $limit } MB) 검색하지도 바꾸지도 않고 그대로 두었습니다. [{ $path }]
grep-result-no-ranges = 이 파일은 범위별로 읽을 수 없습니다
tags-list-title-keyword = 키워드를 지정하여 태그 점프
tags-list-keyword-hint = 키워드
tags-list-name = 태그
tags-list-row = { $keyword }, { $line }번째 줄, { $kind }, { $file }
tags-list-row-with-note = { $keyword }, { $line }번째 줄, { $kind }, { $file }, { $note }
tags-list-keyword-name = 키워드
tags-list-keyword-history = 키워드 기록
tags-make-browse = 태그를 만들 폴더 찾아보기
tags-make-stop = 중지(X)
tags-make-no-ctags =
    태그 만들기 명령을 실행하지 못했습니다.

    { $command } 프로그램을 찾을 수 없습니다.

    ctags(Universal Ctags 등)를 설치하여 PATH에 있는 폴더나 MATSU Editor와 같은 폴더에 두십시오. MATSU Editor에는 ctags가 들어 있지 않습니다.
