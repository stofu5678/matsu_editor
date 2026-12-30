# 韓国語（ko）

韓国語の言葉と形の決まり。どの言語にも当てはまる決まりは [表示の文言と翻訳](../translation.md) にある。サクラエディタに韓国語版はないので、文言はすべて MATSU Editor のために書いた。語は、Windows、VS Code、Notepad++ の韓国語で普通のものにする（文言は写さない）。

## 言葉の表

| 日本語 | 英語 | 韓国語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | 공통 설정 | |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | 파일 형식별 설정、파일 형식 목록 | 前後で分かる所は 형식 だけでよい |
| 設定（もの、一番上のメニュー） | settings、Options | 설정 | |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | 도구 모음、상태 표시줄、탭 표시줄、미니맵 | |
| アウトプット | Output Window | 출력 창 | 狭い所は 출력 |
| アウトライン解析 | Outline Analysis | 개요 분석 | ペインと題は 개요 |
| 正規表現 | regex | 정규식 | |
| 折り返し、折り返し桁数 | wrap、Wrap Width | 자동 줄 바꿈、자동 줄 바꿈 열 수 | 「改行」の 줄 바꿈 と分けるため、자동 を省かない |
| 改行単位、折り返し単位 | whole lines、wrapped lines | 실제 줄、화면 줄 | 数え方と範囲。省かない |
| 桁、行 | column、line | 열、줄 | 一覧の見出しの行だけは 행 |
| 行番号 | Line Number | 줄 번호 | |
| 番号（一覧の見出し） | No. | 번호 | |
| 改行、改行コード | line break、line ending | 줄 바꿈（文字は 줄 바꿈 문자）、줄 끝 문자 | |
| 入力改行コード | Input Line Ending | 입력할 줄 끝 문자 | Enter で入る改行 |
| 文字コード、文字コードセット | encoding | 인코딩 | カーソル位置の文字の値だけは 문자 코드 |
| 選択範囲、矩形選択、矩形貼り付け | selection、box selection、box paste | 선택 영역、사각형 선택、사각형 붙여넣기 | |
| カーソル、キャレット | cursor | 커서 | |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | 단어 단위로、대/소문자 구분 | |
| 前方(↓)、後方(↑) | forward、backward | 아래쪽(↓)、위쪽(↑) | 다음、이전 は「次」「前」 |
| 対括弧 | matching bracket | 짝이 되는 괄호 | |
| 全角、半角 | full-width、half-width | 전각、반각 | |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | 줄 머리 금칙、줄 끝 금칙 | |
| ぶら下げ | hang | 줄 밖에 두기 | 내어쓰기 は逆インデント |
| 検索、置換 | find・search、replace | 찾기（ボタンと欄）・검색（働き）、바꾸기 | |
| ブックマーク、該当行マーク | bookmark | 책갈피、일치하는 줄에 책갈피 | |
| タグジャンプ | Tag Jump | 태그 점프 | |
| タブ、TAB（文字） | tab、tab | 탭、탭 문자 | 前後で分かる所は 탭 だけでよい |
| 実行 | run | 실행 | |
| 中断、中止 | stop | 중지 | Windows の「中止・再試行・無視」だけは 중단 |
| 元に戻す、やり直し | undo、redo | 실행 취소、다시 실행 | |
| キャンセル、取り消し | cancel | 취소 | |
| OK | OK | 확인 | 文の中では '확인' |
| 削除 | delete | 삭제 | プラグインの登録を外すときは 제거、設定の「履歴のクリア」と「クリア」は 지우기 |
| 保存、上書き保存 | save | 저장 | |
| 上書き | overwrite | 덮어쓰기 | 入力のモードは 겹쳐쓰기。ステータスバーは 겹침 |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | 다시 열기、다시 불러오기 | |
| 控え、一時の控え | copy、temporary copy | 사본、임시 사본 | バックアップの設定で作るものは 백업 |
| 参照（ボタン） | Browse | 찾아보기 | |
| 登録、未登録 | register、unregistered | 등록、등록 안 됨 | |
| 排他制御 | Exclusive | 파일 잠금 | |
| インデント、逆インデント | indent、unindent | 들여쓰기、내어쓰기 | |
| マージ（重複行の削除） | merge | 중복 줄 삭제 | 병합 は行をつなぐことに読める |
| 割り付け（印刷） | layout | 페이지 배치 | |
| 除外、除外ファイル | exclude、excluded files | 제외、제외할 파일 | 「〜以外」は 이외 |
| 比較するファイル、相手のファイル | file to compare | 비교 대상 파일 | |
| 任意（自分で決める） | custom | 사용자 지정 | |
| お気に入り | favorites | 즐겨찾기 | |
| 履歴 | history | 기록 | |
| キー割り当て | key assignment | 키 할당 | |
| 機能、関数名（マクロ） | function、macro function | 기능、매크로 함수 | |
| 戻す（保存していない文書を、次の起動で） | restore | 복원 | |
| キーマクロ | key macro | 키 매크로 | |
| 入力補完、候補 | Input Completion、candidate | 자동 완성、후보 | |
| キーワードヘルプ | Keyword Help | 키워드 도움말 | |
| 強調キーワード | Keyword Highlight | 강조 키워드 | 1 つのまとまりは 세트 |
| 辞書、単語ファイル | dictionary、lexicon file | 사전、단어 파일 | |
| 支援 | Support | 보조 | 지원 は「対応している」と読める |
| プロファイル | profile | 프로필 | |
| コントロールコード | control code | 제어 문자 | |
| タスクトレイ | system tray | 시스템 트레이 | |
| 段（印刷） | column | 단 | |
| 印刷ページ設定 | Page Setup | 페이지 설정 | |
| 常駐 | resident | 상주 | |
| 別のマツエディタ | another MATSU Editor | 실행 중인 다른 MATSU Editor | 同時に動いているもう 1 つ |
| Shift、Ctrl、Alt | Shift、Ctrl、Alt | Shift、Ctrl、Alt | |
| Ins、Del、BkSp、Home、End、PgUp、PgDn、Esc、Enter、Space | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、Spacebar | Ins、Del、Backspace、Home、End、PgUp、PgDn、Esc、Enter、스페이스바 | |
| 枠（ワンライナー、生成 AI） | slot | 슬롯 | |
| プラグイン、ジャック | plugin、jack | 플러그인、연결 지점 | |
| 拡張子 | extension | 확장명 | |
| フォルダー、カレントフォルダー、カレントディレクトリ | folder、current folder、Current Directory | 폴더、현재 폴더、현재 디렉터리 | 外部コマンドの作業場所だけ 디렉터리 |
| ワンライナー | one-liner | 원라이너 | |
| 生成 AI、プロンプト | generative AI、prompt | 생성형 AI、프롬프트 | |
| シェル | shell | 셸 | |
| 秘密、トークン | secret、token | 비밀 정보、토큰 | 秘密鍵は 비밀 키 |
| 送り先 | destination | 전송처 | 標準出力の送り先は 보낼 곳 |
| 指示、ひな形 | instructions、template | 지시、템플릿 | 「指示をつけて」は 지시를 추가하여 |
| 結果の置き場所 | place of the result | 결과 위치 | |
| 配布元 | distribution site | 배포 사이트 | 「信頼できる配布元」は 출처 |
| 有効にする、無効にする | enable、disable | 사용、사용 안 함 | |
| インポート、エクスポート | import、export | 가져오기、내보내기 | |

キーの名前の出典: Microsoft の「キーボード ショートカット」のページ（[Windows](https://support.microsoft.com/ko-kr/accessibility/windows/keyboard-shortcuts-in-windows)、[Word](https://support.microsoft.com/ko-kr/accessibility/word/keyboard-shortcuts-in-word)、[Excel](https://support.microsoft.com/ko-kr/accessibility/excel/keyboard-shortcuts-in-excel)。2026-12-30 に見た）。名前だけを確かめ、文は写していない。ページは Backspace を 백스페이스、Ins を Insert と 삽입 と書いているが、英語の名前にそろえた。

## 形

- 命令とボタンは、名詞か `-기` の形（`저장`、`찾기`）。チェックボックスも同じ。しないことは `안 함`、`-지 않음`
- 文は `합니다` の形。「〜してください」は `-하십시오`、問いは `-하시겠습니까?`。ステータスバーの「〜した」も `-했습니다` にする
- 分かち書きは韓国語の正書法に従う。`붙여넣기`、`즐겨찾기`、`들여쓰기` は 1 語
- 値の後ろの助詞は、値の終わりの音で形が変わるので、助詞の要らない文にする。`… : { $name }` か、値の後ろに名詞を置く（`'{ $name }' 플러그인을`）。どうしても要るときは `은(는)`、`이(가)`、`을(를)` と両方を書く。括弧に入れた値の後ろの助詞は、括弧の前の語に合わせる（`문자({ $character })가`）。`의`、`에`、`에서` は形が変わらないので、そのまま付けてよい
- 数と単位は付ける（`{ $count }개`、`{ $line }줄`）。`MB` のようなラテン文字の単位は空ける。形は数で変わらない
- 約物は半角（`. , : ? !`）で、前に空白を置かない。文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない。開き括弧は、文や値の後ろの補足でも、前の語に付ける（韓国語の正書法）。空けるのは、`(중지: Esc)` のように独立して並べるものと、パスの後ろに足すものだけ
- ボタンや欄の名前は `' '` で囲む。曲がった引用符は使わない。箇条書きの印は `•`、並べる語の間は `,`
- 省略の印は `...`。日本語にあれば付ける
- 漢字と仮名は使わない。日本語の文字の種類は `히라가나`、`가타카나`
- 既定の書式（`defaults.ftl`）の日付は `yyyy년 M월 d일 dddd`、時刻は `tt h:mm:ss`（「오후 3:05:07」）

## 画面での行の変わり方

GPUI は、ハングルのどの字の間でも行を変える。韓国語の組版では空白で変えるのが普通だが、語の途中で変わっても字は欠けない。ボタンと見出しは、1 行に収まる短い語にする。
