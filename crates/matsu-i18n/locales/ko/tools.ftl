### The texts of the one-liners, of sending to a generative AI (the two windows before it, the log), of the options
### of a plugin, of running on a database, and of the shell tab.
###
### Sakura Editor has no Korean. All the texts were written for MATSU Editor (docs/translation/ko.md).

## ワンライナー: the dialog

oneliner-title = 원라이너를 입력하여 실행
oneliner-run = 실행(E)
oneliner-register = 등록...(T)
oneliner-place = 결과 위치
oneliner-replace = 바꾸기(R)
oneliner-next-line = 다음 줄에 넣기(N)
oneliner-output = 출력 창에 표시(O)
oneliner-input-note = 선택한 문자열(없으면 문서 전체)이 표준 입력으로 전달됩니다.
oneliner-line-hint = 원라이너(예: sort -u)
oneliner-name-hint = 이름
oneliner-history = 기록
oneliner-no-history = (기록 없음)
oneliner-register-ok = 등록
oneliner-register-back = 돌아가기
oneliner-no-line = 원라이너를 입력하십시오.
oneliner-no-line-to-register = 등록할 원라이너를 입력하십시오.
oneliner-registered = 원라이너 { $number }번에 등록했습니다.
oneliner-error-full = 등록할 수 있는 원라이너({ $max }개)를 모두 사용하고 있습니다. 설정에서 슬롯을 비우십시오.
oneliner-error-empty = 원라이너가 비어 있습니다.
oneliner-error-line-break = 이름과 원라이너는 각각 한 줄로 적으십시오.
oneliner-error-name-too-long = 이름이 너무 깁니다.
oneliner-error-line-too-long = 원라이너가 너무 깁니다.
oneliner-error-cannot-register = 등록할 수 없습니다: { $reason }

## ワンライナー: the messages of a run

oneliner-not-registered = 원라이너 { $number }번은 등록되어 있지 않습니다.
oneliner-ai-slot = 이 슬롯은 생성형 AI 슬롯입니다. 내용을 생성형 AI 설정으로 옮기십시오.
oneliner-cannot-edit = 이 창은 편집할 수 없으므로 원라이너를 실행하지 않습니다.
oneliner-canceled = 원라이너를 중지했습니다.
oneliner-failed =
    원라이너를 실행하지 못했습니다.

    { $line }

    { $reason }
oneliner-error-shell =
    셸 설정을 사용할 수 없습니다.
    { $reason }
oneliner-error-encoding = 입력에 셸(cmd)의 인코딩으로 표현할 수 없는 문자(이모지 등)가 있어 실행하지 않았습니다.
oneliner-error-input =
    입력을 읽을 수 없었습니다.
    { $reason }
oneliner-error-shell-start =
    셸을 시작할 수 없었습니다: { $program }
    { $reason }
oneliner-error-output-too-large = 출력이 { $size } MiB를 초과하여 중지했습니다. 문서는 변경하지 않았습니다.
oneliner-error-input-unchanged =
    입력을 읽을 수 없었습니다. 문서는 변경하지 않았습니다.
    { $reason }
oneliner-error-cannot-insert =
    결과를 문서에 넣을 수 없었습니다. 문서는 변경하지 않았습니다.
    { $reason }
oneliner-stderr = 표준 오류 출력
oneliner-truncated = (이하 생략)
oneliner-powershell-hint = 선택 영역은 $input으로 읽을 수 있습니다(예: $input | ForEach-Object {"{"} $_.ToUpper() {"}"})
oneliner-document-changed = 문서가 변경되어 결과를 넣지 않았습니다.
oneliner-log-busy = 다른 명령을 실행하는 중이어서 중지했습니다.
oneliner-log-closed = 문서가 닫혀서 중지했습니다.
oneliner-log-canceled = 취소되어 중지했습니다.

## 生成 AI: the menu and the messages

ai-send-plain-menu = 그대로 보내기
ai-send-plain-notice = 선택한 문자열이 그대로 프롬프트로 전송됩니다
ai-send-plain-notice-document = 문서 전체가 그대로 프롬프트로 전송됩니다
ai-send-not-registered = 생성형 AI 전송처 { $number }번은 등록되어 있지 않습니다.
ai-send-no-destination = 생성형 AI 전송처가 등록되어 있지 않습니다.
ai-send-cannot-edit = 이 창은 편집할 수 없으므로 생성형 AI로 보내지 않습니다.
ai-send-no-text = 보낼 텍스트가 없습니다. 생성형 AI로 보내지 않았습니다.
ai-send-cannot-read =
    보낼 텍스트를 읽을 수 없었습니다.
    { $reason }
ai-send-no-folder =
    작업용 폴더를 만들 수 없었습니다.
    { $reason }
ai-send-declined = 생성형 AI로 보내지 않기로 하여 전송하지 않았습니다.
ai-send-not-shown = 확인 창을 표시할 수 없어 전송하지 않았습니다.
ai-send-changed = 문서나 설정이 변경되어 전송하지 않았습니다.
ai-send-document-changed = 문서가 변경되어 전송하지 않았습니다.
ai-send-no-log = AI 로그를 열 수 없어 전송하지 않았습니다.
ai-send-recorded = AI 로그에 기록했습니다('{ $command }')
ai-send-recorded-part = AI 로그에 앞부분만 기록했습니다('{ $command }')
ai-send-not-recorded = AI 로그에 기록이 남아 있지 않습니다.
ai-send-log-declined = 보내지 않았습니다. 확인 창에서 '{ $button }' 버튼을 선택했거나 창을 닫았습니다.
ai-send-move-failed = 원라이너의 생성형 AI 슬롯을 생성형 AI 전송처([AI])로 옮기지 못했습니다: { $reason }. 옮길 수 있을 때까지 그 슬롯은 실행되지 않습니다.
ai-send-moved = 원라이너의 생성형 AI 슬롯 { $count }개를 생성형 AI 전송처([AI])로 옮겼습니다. 옮긴 슬롯을 호출하던 키 할당, 사용자 지정 메뉴, 도구 모음, 매크로(F_ONELINER_n, OneLinern)로는 더 이상 호출할 수 없습니다.
ai-send-move-full = 생성형 AI 전송처([AI])가 가득 차서 원라이너의 생성형 AI 슬롯 { $count }개를 옮기지 못했습니다. 빈자리가 생길 때까지 그 슬롯은 실행되지 않습니다.

## 生成 AI: the window before sending

ai-confirm-title = AI로 보내기 전 확인
ai-confirm-send = 보내기
ai-confirm-dont-send = 보내지 않음
ai-confirm-dont-ask = 다음부터 묻지 않음(이 전송처만)
ai-confirm-destination = 전송처: { $name }
ai-confirm-command = 명령: { $command }
ai-confirm-counts = { $chars }자 / { $lines }줄 / { $size }
ai-confirm-counts-at-least = { $chars }자 이상 / { $lines }줄 / { $size }
ai-confirm-large = 텍스트가 큽니다({ $size } 초과). 정말로 전체를 보낼지 확인하십시오. 처음에는 '{ $button }' 버튼이 선택되어 있습니다.
ai-confirm-secrets = 경고: 비밀 정보(API 키, 토큰, 비밀 키 등)로 보이는 줄이 { $count }줄 있습니다. 일부를 가려서 표시합니다.
ai-confirm-secret-line = { $line }번째 줄({ $kinds }): { $text }
ai-confirm-secret-separator = ,{" "}
ai-confirm-secret-api-key = API 키(sk-)
ai-confirm-secret-github = GitHub 토큰
ai-confirm-secret-gitlab = GitLab 토큰
ai-confirm-secret-aws = AWS 액세스 키
ai-confirm-secret-private-key = 비밀 키
ai-confirm-secret-slack = Slack 토큰
ai-confirm-secret-google = Google API 키
ai-confirm-secret-stripe = Stripe 키
ai-confirm-secret-jwt = JWT
ai-confirm-secret-bearer = Bearer 토큰
ai-confirm-secret-url-password = URL에 들어 있는 비밀번호
ai-confirm-more-secrets = 그 밖에 { $count }줄
ai-confirm-text = 보낼 텍스트(처음과 끝. 비밀 정보로 보이는 부분은 가렸습니다)
ai-confirm-empty = (비어 있음)
ai-confirm-omitted = ({ $count }줄 생략)
ai-confirm-partly-checked = 텍스트가 크기 때문에 비밀 정보로 보이는 줄은 앞부분 일부에서만 검사했습니다. 표시된 문자 수는 실제보다 적습니다.
ai-confirm-tools-note = MATSU Editor는 이 명령의 플래그가 AI의 도구를 정말로 끄는지 확인할 수 없습니다.
ai-confirm-secrets-note = 비밀 정보로 보이는 줄은 문자열의 형식을 기준으로 찾습니다. 찾아내지 못하는 비밀 정보도 있습니다.
ai-confirm-text-name = 보낼 텍스트
ai-confirm-secrets-name = 비밀 정보로 보이는 줄

## 生成 AI: the window with instructions

ai-ask-title = 지시를 추가하여 AI로 보내기
ai-ask-instructions = 지시(무엇을 할지)
ai-ask-hint = 무엇을 할지 적으십시오(예: 영어로 번역해 줘)
ai-ask-history = 이전 지시(클릭하면 입력됩니다. 빈칸에서 ↑ ↓ 키로도 선택할 수 있습니다)
ai-ask-destinations = 전송처
ai-ask-lead = 지시와 선택한 문자열을 이은 내용이 그대로 표준 입력으로 전송됩니다
ai-ask-lead-empty = 지시가 비어 있습니다. 지시를 입력하면 보낼 내용이 여기에 표시됩니다(지금은 선택한 문자열만 표시하고 있습니다)
ai-ask-lead-document = 지시와 문서 전체를 이은 내용이 그대로 표준 입력으로 전송됩니다
ai-ask-lead-empty-document = 지시가 비어 있습니다. 지시를 입력하면 보낼 내용이 여기에 표시됩니다(지금은 문서 전체만 표시하고 있습니다)
ai-ask-instructions-name = 지시
ai-ask-history-name = 이전 지시

## AI ログ

ai-log-caption = AI 로그
ai-log-tooltip = AI 로그: 생성형 AI로 보낸 텍스트와 답변(메모리에만 두며, 탭을 닫으면 사라집니다)
ai-log-header = AI 로그: 생성형 AI로 보낸 텍스트와 그 답변(메모리에만 두고 파일에는 쓰지 않습니다. 탭을 닫으면 사라집니다)
ai-log-empty = 아직 기록이 없습니다.
ai-log-started = 시작: { $time }
ai-log-running = 상태: { $running }
ai-log-running-word = 실행 중
ai-log-ended = 상태: 종료 코드 { $code }, { $time }
ai-log-ended-without-code = 상태: 종료 코드 없음, { $time }
ai-log-seconds = { $seconds }초
ai-log-minutes = { $minutes }분 { $seconds }초
ai-log-mode-a = 모드: a(선택한 문자열을 그대로 보냄)
ai-log-mode-a-document = 모드: a(문서 전체를 그대로 보냄)
ai-log-mode-b = 모드: b(지시를 추가하여 보냄)
ai-log-mode-a-not-sent = 모드: a(보내지 않음)
ai-log-mode-b-not-sent = 모드: b(보내지 않음)
ai-log-command-line = 명령줄
ai-log-instructions = 지시
ai-log-input = 입력
ai-log-answer = 답변(표준 출력)
ai-log-stderr = 표준 오류
ai-log-characters = ({ $count }자)
ai-log-cut = 길어서 처음 { $size } KiB만 남겼습니다(원래 크기 { $original }바이트).
ai-log-none = (없음)

## プラグインの設定 (the dialog IDD_PLUGIN_OPTION)

plugin-option-title = { $name } 플러그인 설정
plugin-option-note = 플러그인의 옵션을 설정하십시오
plugin-option-none = 지정할 수 있는 옵션이 없습니다
plugin-option-item = 항목
plugin-option-value = 값
plugin-option-value-label = 값:
plugin-option-readme = ReadMe(M)
plugin-option-select-folder = { $label } 선택

## プラグインの設定: texts of MATSU Editor

plugin-option-cannot-save =
    옵션을 저장하지 못했습니다
    이유: { $reason }
plugin-option-list-name = 옵션
plugin-option-row-name = { $label }, { $value }
plugin-option-on = 켬
plugin-option-off = 끔
plugin-option-browse-name = 폴더 선택
plugin-option-up-name = 늘리기
plugin-option-down-name = 줄이기

## データベースで実行

database-no-place = 데이터베이스 연결 설정 파일(databases.ini)의 위치를 정할 수 없습니다.
database-cannot-read =
    연결 설정 파일을 읽을 수 없습니다.

    { $path }

    { $reason }
database-no-default =
    사용할 데이터베이스 연결이 정해져 있지 않습니다.

    { $path }
    이 파일의 [Database]에 있는 Default=에 [Connection.이름]의 이름을 적으십시오.

    연결을 선택하여 실행하기만 하려면 도구 메뉴의 '{ $command }' 명령을 사용할 수 있습니다.
database-cannot-use =
    연결을 사용할 수 없습니다.

    { $path }

    { $reason }
database-problem-name = 연결 이름 { $name }은(는) 사용할 수 없습니다.
database-problem-kind = 연결 { $name }: Kind={ $value }은(는) 알 수 없는 종류입니다.
database-problem-encoding = 연결 { $name }: 인코딩 { $value }은(는) 알 수 없는 이름입니다.
database-problem-no-command = 연결 { $name }에 Command=가 없습니다.
database-problem-no-default = Default={ $name }에 해당하는 연결이 파일에 없습니다.
database-example-question =
    데이터베이스 연결 설정 파일이 없습니다.

    { $path }

    예가 들어 있는 파일을 만드시겠습니까?
database-example-create = 만들기
database-example-dont-create = 만들지 않음
database-example-made =
    만들었습니다.

    { $path }

    사용할 연결을 골라 [Database]의 Default=에 그 이름을 적으십시오. psql, mysql, sqlite3의 예는 실제 클라이언트 프로그램으로 확인했지만 sqlplus, sqlcmd, bq의 예는 확인하지 않았습니다. 어느 예든 호스트 이름이나 데이터베이스 이름 등을 자신의 것으로 고치십시오. 비밀번호는 적지 마십시오.
database-example-failed =
    파일을 만들 수 없습니다.

    { $path }

    { $reason }
database-choose-title = 연결을 선택하여 데이터베이스에서 실행
database-choose-message = 실행에 사용할 연결을 선택하십시오.
database-choose-password = (비밀번호가 적혀 있는 것 같습니다: { $word }. 실행할 수 없습니다)
database-choose-problems = 사용할 수 없는 연결이 있습니다. { $problems }
database-choose-row-name = { $name }, { $kind }, { $command }
database-choose-none =
    선택할 수 있는 연결이 없습니다.

    { $path }
    이 파일에 [Connection.이름]을 적으십시오.
database-password = 연결 { $name }의 명령에 비밀번호가 적혀 있는 것 같습니다({ $word }).

    비밀번호는 명령에 적지 말고 클라이언트 프로그램의 기능(~/.pgpass, mysql_config_editor, Oracle Wallet, gcloud auth, Windows 통합 인증 등)에 맡기십시오. 실행하지 않습니다.
database-save-question =
    { $title }
    변경된 내용이 있습니다. 데이터베이스에서 실행하기 전에 저장하시겠습니까?
database-save-yes = 예
database-save-no = 아니요
database-not-saved = SQL을 파일로 저장하지 않으면 데이터베이스에서 실행할 수 없습니다.
database-file-name-unreadable = 파일 이름을 문자로 읽을 수 없어 실행할 수 없습니다.
database-cannot-run =
    연결 { $name }에서 실행할 수 없습니다.

    { $reason }
database-error-no-file = 실행할 파일이 없습니다.
database-error-file-name = 파일 이름에 명령으로 안전하게 전달할 수 없는 문자({ $character })가 있습니다. 이름을 바꾼 후에 실행하십시오. 연결의 명령이 psql이나 mysql 같은 클라이언트 프로그램으로 시작하는 하나의 명령이면 공백 등이 들어 있는 이름도 사용할 수 있습니다.
database-error-character-space = 공백
database-error-character-wide-space = 전각 공백
database-error-escape = 연결의 명령에서 $F 바로 앞에 \ 또는 ^가 있습니다. 파일 이름을 안전하게 전달할 수 없으므로 명령을 고쳐 적으십시오.
database-error-too-long = 명령이 너무 깁니다({ $max }자까지). 파일 경로나 연결 명령을 짧게 하십시오.

## シェルのタブ

terminal-title = 셸: { $title }
terminal-caption-ended = { $title }(종료됨)
terminal-no-name = 셸
terminal-ended = 셸이 종료되었습니다
terminal-ended-with-code = 셸이 종료되었습니다(종료 코드 { $code })
terminal-close-one = 셸이 실행 중입니다. 닫으면 셸과 그 안에서 실행 중인 프로그램이 종료됩니다. 닫으시겠습니까?
terminal-close-many = 셸 { $count }개가 실행 중입니다. 닫으면 셸과 그 안에서 실행 중인 프로그램이 종료됩니다. 닫으시겠습니까?
terminal-paste-question = { $lines }줄의 텍스트를 붙여넣습니다. 셸에서는 붙여넣은 줄이 줄 바꿈마다 명령으로 실행될 수 있습니다. 붙여넣으시겠습니까?
terminal-link-question =
    다음 링크를 브라우저에서 여시겠습니까?
    { $address }
terminal-link-refused =
    이 링크는 열 수 없습니다. http와 https 링크만 열 수 있습니다(사용자 이름이 들어 있는 주소도 열지 않습니다).
    { $address }
