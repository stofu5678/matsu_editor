### The texts of the type settings (タイプ別設定): the names of the pages, and the pages スクリーン, ウィンドウ, 支援 and
### キーワードヘルプ, and the choice of the keyword sets, which the page カラー opens. The texts of the pages カラー and
### 正規表現キーワード are in types-color.ftl.
### The texts under "Texts of MATSU Editor" are not Sakura's.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## The names of the pages

types-page-screen = 화면
types-page-color = 색
types-page-window = 창
types-page-support = 보조
types-page-regex = 정규식 키워드
types-page-keyhelp = 키워드 도움말

## スクリーン (the dialog IDD_PROP_SCREEN)

types-screen-type-name = 설정 이름(&N)
types-screen-type-exts = 파일 확장명(&X)
types-screen-group-layout = 레이아웃
types-screen-wrap-method = 자동 줄 바꿈 방법(&<)
types-screen-wrap-method-none = 자동 줄 바꿈 안 함
types-screen-wrap-method-column = 지정한 열에서 자동 줄 바꿈
types-screen-wrap-method-window = 창 오른쪽 끝에서 자동 줄 바꿈
types-screen-max-line-ketas = 자동 줄 바꿈 열 수(&R)
types-screen-column-space = 문자 간격(&C)
types-screen-column-space-after = 픽셀
types-screen-line-space = 줄 간격(&L)
types-screen-line-space-after = 픽셀
types-screen-tab-space = 탭 너비(&T)
types-screen-tab-arrow = 탭 문자 표시(&A)
types-screen-tab-arrow-character = 문자 지정
types-screen-tab-arrow-short = 짧은 화살표
types-screen-tab-arrow-long = 긴 화살표
types-screen-ins-space = 공백 삽입(&P)
types-screen-tsv-mode-none = 일반
types-screen-tsv-mode-tsv = TSV
types-screen-tsv-mode-csv = CSV
types-screen-group-indent = 들여쓰기
types-screen-auto-indent = 자동 들여쓰기(&U)
types-screen-auto-indent-zenspace = 전각 공백 포함(&Z)
types-screen-smart-indent = 스마트 들여쓰기(&S)
types-screen-smart-indent-none = 없음
types-screen-smart-indent-c-cpp = C/C++
types-screen-indent-chars = 그 밖의 들여쓰기 대상 문자(&I)
types-screen-indent-layout = 자동 줄 바꿈 시 들여쓰기(&2)
types-screen-indent-layout-none = 없음
types-screen-indent-layout-tx2x = tx2x
types-screen-indent-layout-line-start = 실제 줄의 처음
types-screen-rtrim-prev-line = 줄을 바꿀 때 줄 끝의 공백 삭제(&E)
types-screen-group-outline = 개요 분석 방법
types-screen-outline-standard = 표준 규칙(&B)
types-screen-outline-c-cpp = C/C++
types-screen-outline-c = C
types-screen-outline-cpp = C++
types-screen-outline-plsql = PL/SQL
types-screen-outline-java = Java
types-screen-outline-cobol = COBOL
types-screen-outline-perl = Perl
types-screen-outline-asm = 어셈블러
types-screen-outline-vb = Visual Basic
types-screen-outline-python = Python
types-screen-outline-erlang = Erlang
types-screen-outline-wztxt = WZ 계층 텍스트
types-screen-outline-html = HTML
types-screen-outline-xml = XML
types-screen-outline-tex = TeX
types-screen-outline-text = 텍스트
types-screen-outline-file = 규칙 파일(&D)
types-screen-outline-rule-browse = (&1)...
types-screen-group-font = 파일 형식별 글꼴
types-screen-use-type-font = 사용(&G)
types-screen-type-font-button = 글꼴(&F)...
types-screen-group-kinsoku = 금칙 처리
types-screen-word-wrap = 영문 단어 단위 자동 줄 바꿈(&W)
types-screen-kinsoku-ret = 줄 바꿈 문자를 줄 밖에 두기(&^)
types-screen-kinsoku-hide = 줄 밖의 문자 숨기기(&-)
types-screen-kinsoku-kuto = 구두점을 줄 밖에 두기(&\)
types-screen-kinsoku-head = 줄 머리 금칙(&[)
types-screen-kinsoku-tail = 줄 끝 금칙(&])

## ウィンドウ (the dialog IDD_PROP_WINDOW)

types-window-group-default-code = 기본 인코딩
types-window-default-eol = 줄 끝 문자(&E)
types-window-default-bom = BOM(&B)
types-window-default-code = 인코딩(&C)
types-window-code-page = CP(&P)
types-window-prior-cesu8 = 자동 감지할 때 CESU-8 우선(&U)
types-window-group-ime = 시작할 때의 IME(일본어 입력기)
types-window-ime-switch = 켜짐/꺼짐 상태(&M)
types-window-ime-switch-keep = 그대로
types-window-ime-switch-on = 항상 켜기
types-window-ime-switch-off = 항상 끄기
types-window-ime-state = 입력 모드(&D)
types-window-ime-state-default = 표준 설정
types-window-ime-state-full = 전각
types-window-ime-state-hiragana = 전각 히라가나
types-window-ime-state-katakana = 전각 가타카나
types-window-ime-state-no-conversion = 변환 안 함
types-window-group-window = 창
types-window-use-doc-icon = 문서 아이콘 사용(&O)
types-window-group-line-num = 줄 번호 표시
types-window-line-num-rows = 화면 줄 기준(&R)
types-window-line-num-lines = 실제 줄 기준(&W)
types-window-line-num-width = 자릿수
types-window-group-line-term = 줄 번호 구분
types-window-line-term-none = 없음(&N)
types-window-line-term-line = 세로줄(&V)
types-window-line-term-other = 사용자 지정(&Y)
types-window-line-term-char = 반각(&S)
types-window-group-bg = 배경 이미지
types-window-bg-browse = ...
types-window-bg-pos = 표시 위치
types-window-bg-pos-top-left = 왼쪽 위
types-window-bg-pos-top-right = 오른쪽 위
types-window-bg-pos-bottom-left = 왼쪽 아래
types-window-bg-pos-bottom-right = 오른쪽 아래
types-window-bg-pos-center = 가운데
types-window-bg-pos-top-center = 가운데 위
types-window-bg-pos-bottom-center = 가운데 아래
types-window-bg-pos-center-left = 가운데 왼쪽
types-window-bg-pos-center-right = 가운데 오른쪽
types-window-bg-offset-x = Offset X
types-window-bg-offset-y = Offset Y
types-window-bg-repeat-x = Repeat X
types-window-bg-repeat-y = Repeat Y
types-window-bg-scroll-x = Scroll X
types-window-bg-scroll-y = Scroll Y
types-window-bg-transparency = 투명도

## 支援 (the dialog IDD_PROP_SUPPORT)

types-support-group-hokan = 자동 완성 기능
types-support-hokan-file = 단어 파일(&W)
types-support-hokan-file-browse = (&1)...
types-support-hokan-type-none = 없음
types-support-hokan-lo-hi-case = 대/소문자 구분 안 함(&I)
types-support-hokan-sources = 후보:
types-support-hokan-by-file = 편집 중인 파일(&F)
types-support-hokan-by-keyword = 강조 키워드(&K)
types-support-group-ext-help = 외부 도움말 설정(&L)
types-support-ext-help-browse = (&2)...
types-support-group-ext-html-help = 외부 HTML 도움말 설정(&P)
types-support-ext-html-help-browse = (&3)...
types-support-html-help-single = 뷰어를 여러 개 실행하지 않음(&N)
types-support-chk-enter-at-end = 저장할 때 줄 끝 문자가 섞여 있으면 경고(&E)
types-support-group-indent-cpp = C/C++ 들여쓰기 상세 설정
types-support-indent-cpp-string = 문자열 무시(&S)
types-support-indent-cpp-comment = 주석 무시(&C)
types-support-indent-cpp-undo = 실행 취소 버퍼 나누기(&U)
types-support-detect-indent = 파일을 읽을 때 들여쓰기 스타일 감지(&T)

## キーワードヘルプ (the dialog IDD_PROP_KEYHELP)

types-keyhelp-use = 키워드 도움말 기능 사용(&K)
types-keyhelp-list = 사전 파일 목록(&L)
types-keyhelp-list-path = 사전 파일
types-keyhelp-list-path-edit = 사전 파일
types-keyhelp-list-about = 사전 설명
types-keyhelp-list-about-edit = 사전 설명
types-keyhelp-import = 가져오기(&I)...
types-keyhelp-export = 내보내기(&X)...
types-keyhelp-all-search = 일치하는 항목을 찾아도 다음 사전 검색(&A)
types-keyhelp-key-disp = 키워드도 표시(&W)
types-keyhelp-prefix = 선택한 문자열로 시작하는 항목 검색(&P)
types-keyhelp-rmenu = 오른쪽 클릭 메뉴(&R)
types-keyhelp-rmenu-none = 표시 안 함
types-keyhelp-rmenu-top = 맨 위에 표시
types-keyhelp-rmenu-bottom = 맨 아래에 표시
types-keyhelp-full = 더 이상 등록할 수 없습니다.
types-keyhelp-already = 이미 등록된 사전입니다.
types-keyhelp-import-invalid-lines =
    일부 데이터를 읽을 수 없었습니다
    잘못된 줄 수: { $count }

## The choice of the keyword sets (the dialog IDD_DIALOG_KEYWORD_SELECT)

types-keyword-title = 강조 키워드 설정
types-keyword-slot = 강조 키워드 { $number }

## Texts of MATSU Editor

types-plugin-not-usable = (사용할 수 없는 플러그인 { $number })
types-plugin-not-resident = { $plugin }(상주 필요: UseCache=1)
types-window-code-page-number = 코드 페이지
types-window-code-page-note = 'CP'에서는 MATSU Editor에 변환표가 있는 코드 페이지만 선택할 수 있습니다. 437, 850 등의 OEM 코드 페이지와 ISO-2022-KR 등 변환표가 없는 것은 선택할 수 없습니다. Windows의 변환 기능을 사용하지 않고 어느 OS에서나 같은 결과를 얻기 위해서입니다.
types-window-ime-note = 이 OS에서는 앱이 IME를 켜고 끄거나 입력 모드를 정할 수 없으므로 사용할 수 없습니다. (Windows의 IMM32에서만 앱이 IME를 조작할 수 있습니다.)
types-window-doc-icon-note = 이 OS에서는 창의 아이콘을 문서마다 바꿀 수 없으므로 사용할 수 없습니다. (탭의 아이콘은 '탭 표시줄'의 '아이콘 표시'에서 정합니다.)
types-keyhelp-list-use = 사용
types-keyhelp-list-use-edit = 사용(○/×)
types-screen-outline-rule-title = 개요 분석 규칙 파일 선택
types-window-bg-title = 배경 이미지 파일 선택
types-support-hokan-file-title = 단어 파일 선택
types-support-ext-help-title = 외부 도움말 파일 선택
types-support-ext-html-help-title = 외부 HTML 도움말 파일 선택
types-keyhelp-import-title = 키워드 도움말 가져오기
types-keyhelp-import-choose = 가져오기
types-screen-tab-view-string-name = 탭 표시에 사용할 문자열
types-screen-tsv-mode-name = TSV 모드
types-screen-outline-name = 표준 규칙의 종류
types-screen-outline-rule-file-name = 규칙 파일
types-screen-outline-rule-browse-name = 규칙 파일 찾아보기
types-screen-kinsoku-kuto-chars-name = 줄 밖에 둘 구두점
types-screen-kinsoku-head-chars-name = 줄 머리 금칙 문자
types-screen-kinsoku-tail-chars-name = 줄 끝 금칙 문자
types-window-bg-path-name = 배경 이미지 파일
types-window-bg-browse-name = 배경 이미지 파일 찾아보기
types-support-hokan-file-browse-name = 단어 파일 찾아보기
types-support-hokan-type-name = 자동 완성 기능의 종류
types-support-ext-help-name = 외부 도움말 설정
types-support-ext-help-browse-name = 외부 도움말 파일 찾아보기
types-support-ext-html-help-name = 외부 HTML 도움말 설정
types-support-ext-html-help-browse-name = 외부 HTML 도움말 파일 찾아보기
types-keyword-slot-name = 강조 키워드 { $number }: { $set }
types-keyword-none = 없음
