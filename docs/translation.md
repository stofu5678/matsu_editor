# 表示の文言と翻訳

画面の文言を書くとき、訳すときの、言葉と形の決まり。しくみと、訳すもの・訳さないものは [ADR-0036](adr/0036-display-languages.md) にある。これから足す言語（fr、es-ES、ko、pt-BR、de）でも、下の「言葉の表」の「1 つのものを 1 つの語で」を守る。

## 置き場所と足し方

- 文言は `crates/matsu-i18n/locales/<言語>/<範囲>.ftl` にある。元は `ja`。`en` は、ほかの言語にない文言の代わりにも使う
- 足すときは、`ja` と `en` の同じ名前のファイルに同じキーで書き、コードから `tr!("キー")` で引く（使い方は `crates/matsu-i18n/src/lib.rs` の先頭）
- 英語の画面は、`MATSU_LANGUAGE=en` と `--separate-process` で起動して見る。簡体字中国語は `MATSU_LANGUAGE=zh-Hans`
- 簡体字中国語は、まだ途中で、設定の画面では選べない。`zh-Hans` のファイルにない文言は、英語で出る
- `defaults.ftl` の値は、利用者の設定ファイルやサクラの既定と比べるのに使う。言い回しを直すために変えない
- 色の名前（`types-color-item-*`）は、正規表現キーワードのファイルから、どの言語の名前でも読む。変えると、前に作ったファイルの色が既定に戻るので、下の表に合わなくても変えない
- サクラにある文言は、サクラの訳を使う（ADR-0036 の決めたこと 9）。正しくて、日本語と同じことを言い、下の表の語を使っていれば、好みで書き換えない。直した理由が分かりにくいときは、`.ftl` のコメントに書く

## テストが確かめること

`crates/matsu-i18n/src/checks.rs` が、次を確かめる（詳しくは ADR-0036 の「CI で確かめること」）。

- コード、`ja`、ほかの言語のキーがそろっている。文法の誤りと、キーの重なりがない
- 埋め込む値（`{ $count }`）とアクセスキー（`(F)`、`(&F)`）が、日本語と同じ
- 英語に、日本語の約物（`「」、。（）：` など）、コロンや `?` の前の空白、語の間の 2 つの空白がない

意味、語の選び方、画面に収まるかは、テストでは分からない。読んで、画面で見る。

## 言葉の表

1 つのものは、どの画面でも 1 つの語で書く。文の中では小文字にしてよい。

| 日本語 | 英語 | 簡体字中国語 | 注 |
|---|---|---|---|
| 共通設定 | Common Settings | 通用设置 | 複数形。Setting にしない |
| タイプ別設定、タイプ別設定一覧 | File Type Settings、File Type List | 文件类型设置、文件类型列表 | Document Type にしない。前後で分かる所は type だけでよい |
| 設定（もの） | settings | 设置 | Setup にしない |
| 設定（一番上のメニュー） | Options | 选项 | サクラの英語版の Option に近い形 |
| ツールバー、ステータスバー、タブバー、ミニマップ | Toolbar、Status Bar、Tab Bar、Minimap | 工具栏、状态栏、标签栏、缩略图 | |
| アウトプット | Output Window | 输出窗口 | |
| アウトライン解析 | Outline Analysis | 大纲分析 | |
| 正規表現 | regex | 正则表达式 | 文の頭では Regex。RegEx、regular expression にしない（色の名前の `RegEx Keyword 1` だけは残す） |
| 折り返し、折り返し桁数 | wrap、Wrap Width | 自动换行、换行宽度 | |
| 改行単位、折り返し単位 | whole lines、wrapped lines | 按换行符、按自动换行 | 行番号の数え方と、移動・削除の範囲。同じ「行」でも結果が違うので、省かない。サクラの中国語は省いていることが多い |
| 桁 | column | 列 | 狭い所は Col |
| 行番号 | Line Number | 行号 | 狭い所は Ln。Line nr. にしない |
| 番号（一覧の見出し） | No. | 编号 | No は「いいえ」と読める |
| 改行、改行コード | line break、line ending | 换行、换行符 | 文字としての改行と、CRLF・LF の種類。newline、end of line type にしない |
| 入力改行コード | Input Line Ending | 输入换行符 | |
| 文字コード、文字コードセット | encoding | 编码 | カーソル位置の文字の値だけは character code |
| 選択範囲、矩形選択 | selection、box selection | 选中区域、框选 | |
| カーソル、キャレット | cursor | 光标 | caret は画面に出さない |
| 単語単位、英大文字と小文字を区別 | Match Whole Word、Case Sensitive | 全词匹配、区分大小写 | |
| 前方(↓)、後方(↑) | forward、backward | 正向、反向 | next、previous は「次」「前」 |
| 対括弧 | matching bracket | 匹配的括号 | |
| 全角、半角 | full-width、half-width | 全角、半角 | 印刷のページ設定だけは、幅が足りないので Fullwidth、Halfwidth |
| 禁則（行頭、行末） | Cannot start a line、Cannot end a line | 避头、避尾 | |
| ぶら下げ | hang | 悬挂 | 行の外に出すこと。「折り返さない」ではない |
| 検索、置換 | find（ボタンと欄）・search（働き）、replace | 查找（ボタンと欄）・搜索（働き）、替换 | |
| 該当行マーク | bookmark（matching lines） | 书签（匹配行） | |
| タグジャンプ | Tag Jump | 标签跳转 | 2 語。中国語の「タブ」は 标签页 と書いて分ける |
| 実行 | run | 运行（プログラムとマクロ）、执行（コマンド） | execute、exec にしない |
| 中断、中止 | stop | 停止 | suspend は「一時停止」になる。Windows の「中止・再試行・無視」だけは Abort。中国語も 暂停 にしない |
| キャンセル、取り消し | cancel | 取消 | canceled（l は 1 つ） |
| 削除 | delete | 删除 | プラグインの登録を外すときは remove（中国語は 移除） |
| 上書き | overwrite | 覆盖 | 上書き保存は Save。中国語の上書き保存は 保存 |
| 開き直す、再読み込み（再ロード） | Re-Open、reload | 重新打开、重新加载 | |
| 控え、一時の控え | copy、temporary copy | 副本、临时副本 | バックアップの設定で作るものは backup |
| 参照（ボタン） | Browse | 浏览 | |
| 登録、登録済み | register、registered | 注册、已注册 | |
| 除外 | exclude | 排除 | except は「〜以外」だけ |
| お気に入り | favorites | 收藏 | |
| キー割り当て | key assignment | 按键绑定 | key binding にしない |
| 機能、関数名（マクロ） | function、macro function | 功能、宏函数 | |
| キーマクロ | key macro | 键盘宏 | keyboard macro にしない |
| 入力補完 | Input Completion | 自动补全 | |
| 強調キーワード | Keyword Highlight | 关键字高亮 | 1 つのまとまりは keyword set（中国語は 关键字组） |
| 辞書、単語ファイル | dictionary、lexicon file | 词典、单词文件 | |
| ファイル名 | file name | 文件名 | 2 語 |
| フォルダー、カレントディレクトリ | folder、Current Directory | 文件夹、当前目录 | 外部コマンドの作業場所だけ directory |
| ワンライナー | one-liner | 单行命令 | 題では One-liner |
| 生成 AI | generative AI | 生成式 AI | |
| 送り先 | destination | 发送目标 | |
| 指示、ひな形 | instructions、template | 指令、模板 | |
| 結果の置き場所 | place of the result | 结果的位置 | |
| 配布元 | distribution site | 发布网站 | 欄の名前。「信頼できる配布元」は source（サイトとは限らない） |
| 有効にする、無効にする | enable、disable | 启用、禁用 | |

## 英語の形

- つづりは米国式（color、canceled、while）
- 機能の名前、メニュー、窓の題、ボタン、見出しは、語の頭を大文字にする。`a`、`the`、`of`、`to`、`with` のような短い語は、先頭のほかは小文字（既定のメニューにある `Send as it is` は、`defaults.ftl` と同じ字のまま）
- チェックボックスとラジオボタンは、文のように書いてよい（`Close existing file when a new one is dropped`）。サクラの大文字のままでもよい。同じ選択肢は、どの窓でも同じ字にする
- 続けて入力を求める機能の `...` は、日本語にあれば付け、なければ付けない
- 文には終わりの点を付ける。ラベルと、日本語に「。」のない短い知らせには付けない
- 引用符はまっすぐな `"`。コロン、`?`、`!` の前に空白を置かない。文の間の空白は 1 つ。括弧の前には空白を置く（アクセスキーの `(F)` の前には置かない）
- 警告、確認、エラーの文では縮めない（`cannot`、`does not`）。ラベルとボタンは `Don't save` でよい
- 省略（`Prev`、`Col`、`Del`）は、幅が足りない所だけにする

### 尋ねる文と、失敗の文

- 消す、上書きする、閉じるの前の問いは、何がどうなるかを先に言い、`Are you sure you want to delete ...?` か `Do you want to ...?` で終える。`OK?` だけにしない
- 問いの答えのボタンは、することを書く（`Send` と `Do not send`、`Overwrite`）。似た 2 つにしない
- 日本語より弱くも強くもしない。保存・削除・送信・同意の文は、日本語と 1 文ずつ比べる
- 失敗は `Could not ...`、`Cannot ...`、`Failed to ...` で始める。ないものは `... was not found`

## 中国語の形

簡体字中国語（`zh-Hans`）の決まり。語は、サクラの中国語版の語が正しく、中国語のソフトで普通に使うものなら、それを使う。迷ったら Windows、Notepad++、VS Code の簡体字中国語で普通の語にする（文言は写さない）。

- 日本語の漢字の語を、そのまま簡体字にしない。検索は 查找・搜索、設定は 设置、変換は 转换、既定は 默认、該当は 匹配
- 文の約物は全角にする（`，。、：；（）？！`）。Microsoft の中国語（簡体字）のスタイルガイドは、ソフトウェアの文言のコロン、`?`、`!`、括弧を半角とするが、MATSU では文を全角でそろえる
- ラベル、ボタン、メニューの終わりには「。」を付けない。ラベルの括弧と、欄の名前の後ろのコロンは、日本語の字（半角か全角か）に合わせる
- 文には「。」を付ける。日本語に「。」のない短い知らせには付けない
- 引用符は `“”`。パスや入力した文字を囲む `'` と `[ ]` は、サクラのまま残してよい
- 漢字と、ラテン文字・数字・埋め込む値の間には、半角の空白を 1 つ置く（`打开 PowerShell`、`{ $count } 行`）。スタイルガイドの例（`Office 云服务`、`将 3 和 2 相加`）と同じ形。約物の隣と、アクセスキーの `(F)` の前には置かない
- 省略の印は `...`。日本語にあれば付け、なければ付けない
- 利用者を呼ぶ言葉は、なくてよければ書かない。要るときは 您（スタイルガイドは 你 だが、サクラの中国語に合わせる）
- 数字、製品名、ファイル名はラテン文字のまま
- `defaults.ftl` は、サクラの中国語版が設定ファイルに書く値と同じ字にする。上の空白の決まりは当てない（`MS-DOS批处理文件`）

## 名前

- 製品名は、どの言語でも `MATSU Editor`（[ADR-0021](adr/0021-rename-to-matsu.md)）。`matsu.ini` のようなファイル名は小文字のまま
- サクラエディタは、画面では `SAKURA Editor`
- `F_*`、マクロの関数名、設定のキー（`plugin.def`、`Plugin.ID`）、コマンドの例は訳さない
