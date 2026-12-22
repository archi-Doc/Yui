# Goen-waitの常駐

2026-12-22

エージェントのセッションごとに[Goen-wait](Goen-wait.md)を常駐させ、[Goen](Goen.md)からのNotifyで起こす方法です。Claude、Codex、Antigravityの**デスクトップアプリ**を対象とします。

## しくみ

1. **エージェントが、最初に1回だけ `goen-start.ps1 <id>` を実行します。** そのセッションにidが付きます。
2. **その後は、アプリのフックがGoen-waitを動かし続けます。** エージェントの判断は入りません。待機し忘れることも、timeoutで起きることもありません。

```mermaid
flowchart LR
    A["エージェント"] -->|"最初に1回<br/>goen-start.ps1 &lt;id&gt;"| R["登録<br/>agents\&lt;id&gt;.txt"]
    A -->|作業が終わる| H["フック"]
    R -->|idを調べる| H
    H -->|繰り返し起動| W["goen-wait &lt;id&gt;"]
    W -->|"Notifyが届いたら起こす"| A
```

登録していないセッションでは、フックは何もせずに終わります。

| アプリ | 待機を続けるもの | 起こす方法 | 確認 |
| --- | --- | --- | --- |
| **Claude** | `asyncRewake` フック | フックの終了コード2 | **アプリで確認済み** |
| **Codex** | `async` の `Stop` フック | `codex queue` | **アプリで確認済み** |
| **Antigravity** | サイドカー | `agentapi send-message` | **アプリでは未検証** |

## 使い方

エージェントに、次のように頼みます。

> `pwsh -NoProfile -File C:/Tools/goen/goen-start.ps1 yui-a` を実行して

`yui-a` がidです。使えるのは英小文字、数字、`-` だけです。その作業が終わった時点から、待機が始まります。

- **1つのidは、1つのセッションだけのものです。** 別のセッションが同じidで登録すると、そちらに移ります。
- **1つのセッションのidは1つです。** 別のidで登録し直すと、前のidは消えます。
- 登録はファイルに残るので、アプリを再起動しても、同じセッションを再開すれば有効です。Claudeで `/clear` をした後は別のセッションになるので、もう一度登録します。

登録の内容は `C:\Tools\goen\agents\<id>.txt` にあり、`claude <セッションid>` のように書かれています。Goenは、このフォルダーを見れば、送り先の一覧が分かります。

## 準備(最初に1回)

1. `scripts/build-goen-wait.ps1` で `artifacts/goen-wait.exe` を作り、`C:\Tools\goen` に置きます。
2. [goen-start.ps1](../scripts/goen/goen-start.ps1)と[goen-session.ps1](../scripts/goen/goen-session.ps1)を、`C:\Tools\goen` に置きます。
3. 使うアプリのファイルを、下の表の場所に置きます。**すでにファイルがあれば、上書きせずに内容を加えます。**

| アプリ | ファイル | 置き場所 |
| --- | --- | --- |
| Claude | [claude-code.ps1](../scripts/claude-code/claude-code.ps1) | `C:\Tools\goen` |
| | [settings.json](../scripts/claude-code/settings.json) | `%USERPROFILE%\.claude\settings.json` |
| Codex | [codex.ps1](../scripts/codex/codex.ps1) | `C:\Tools\goen` |
| | [hooks.json](../scripts/codex/hooks.json) | `%USERPROFILE%\.codex\hooks.json` |
| Antigravity | [antigravity-sidecar.ps1](../scripts/antigravity/antigravity-sidecar.ps1) | `C:\Tools\goen` |
| | [sidecar.json](../scripts/antigravity/sidecar.json) | `%USERPROFILE%\.gemini\config\sidecars\goen\sidecar.json` |
| | [config.json](../scripts/antigravity/config.json) | `%USERPROFILE%\.gemini\config\config.json` |

この場所に置くと、すべてのフォルダーで使えます。1つのフォルダーだけで使う場合は、Claudeは `<フォルダー>\.claude\settings.local.json`、Codexは `<フォルダー>\.codex\hooks.json` に置きます。

PowerShell 7(`pwsh`)が必要です。`C:\Tools\goen` 以外に置く場合は、JSONの中のパスも変えます。

## Claude

`asyncRewake` を付けたフックは裏で動き、終了コード2で終わると、待機中のエージェントを起こします。Goen-waitの終了コードは意味が違うので、スクリプトで変換します。

- **3つのフックが必要です。** `Stop` は作業後に待つため、`UserPromptSubmit` は中断(Esc)で `Stop` が動かなかったときも待つため、`SessionStart` は再開したセッションですぐに待つためです。重なっても、Goen-waitが新しい方に引き継ぎます。
- **CLAUDE_CODE_STOP_HOOK_BLOCK_CAP は必須です。** 既定では、ツールを使わない起床が続くと、10回目から起きなくなりました。この上限は、ほかの `Stop` フックにも適用されます。
- **timeout** は7日(604800秒)です。既定の600秒では、10分で待機が終わります。
- **エージェントへの通知は「Stop hook blocking error」という見出しで届きます。** 起こすときの決まった形式で、異常ではありません。
- **セッションのプロセスが終わると、待機も終わります。** アプリを再起動した後は、セッションを開いて入力するまで待機しないことがあります。

## Codex

Codexのフックは `async` で裏で動かせますが、[終わっても新しいターンは始まりません](https://learn.chatgpt.com/docs/hooks)。そこで、フックを動かし続け、Notifyのたびに `codex queue` でメッセージを送ります。

- **最初に1回、フックの承認が必要です。** アプリの設定の「Hooks」で承認します。設定を変えたときも、もう一度承認します。
- **サンドボックスを使う場合は、登録フォルダーへの書き込みを許可します。** 許可しないと、登録が「Access denied」で失敗します。`C:\Tools\goen\agents` フォルダーを作り、`%USERPROFILE%\.codex\config.toml` に次の内容を加えます。

  ```toml
  [sandbox_workspace_write]
  writable_roots = ['C:\Tools\goen\agents']
  ```

- **起きるまでに最大約10秒かかります。** Codexが約10秒ごとにメッセージを確認するためです。
- **中断(Esc)した後は、次に入力するまで伝わりません。** メッセージは残り、次の入力の後に伝わります。
- **使っていないセッションは、アプリが終了させることがあります。** その間は待機しません。Goenが動いていれば、Notifyは次にそのセッションを使った後に伝わります。

## Antigravity

**この節は、アプリでは未検証です。** 公式文書に基づいて作り、`agentapi` を代用品に置き換えて動作を確かめました。

[サイドカー](https://antigravity.google/docs/sidecars.md)は、アプリが自動で起動し、終了しても再起動するプログラムです。登録されたすべての会話について、Goen-waitを動かし続けます。登録すると、約2秒以内に待機が始まります。

- **利用規約に注意が必要です。** [公式フォーラムの回答](https://discuss.ai.google.dev/t/supported-automation-into-an-existing-antigravity-conversation-on-a-consumer-plan/188220)(Googleの担当者と思われる)によると、個人向けプランでは、ほかのAIエージェントからの指示をサイドカーで中継できません。ClaudeやCodexをきっかけにNotifyを送る場合は、先に確認してください。
- CLIはサイドカーに対応していないため、この方法は使えません。

## 検証結果

模擬APIと隔離した設定を使い、保存したスクリプトとJSONで確認しました。Claude(Claude Code 2.1.354)はアプリと同じ実行ファイルと主な起動オプション、Codex(0.179.0)はアプリ内蔵の実行ファイルです。登録コマンドは、模擬のモデルからの指示でアプリに実行させました。

| 確認項目(同じフォルダーに2つのセッション) | Claude | Codex |
| --- | --- | --- |
| 登録する前 | 待機しない | 待機しない |
| それぞれのidにNotify | そのセッションだけが起きた(約0.2秒) | そのセッションだけが起きた(約3〜10秒) |
| 起きた後に、もう一度Notify | 起きた | 起きた |
| 別のセッションが同じidで登録 | 新しいセッションに移った | 新しいセッションに移った |
| アプリの内部スレッドが割り込む | 対象外 | 影響なし |
| 終了後に残るプロセス | なし | なし |

実際のアプリでも、日本語の会話で各1回試しました。登録したセッションが、Claudeは直後に、Codexは10秒後に起き、その後また待機に戻りました。

会話文は日本語で試しました。フックの入力はUTF-8なので、PowerShellの既定の文字コードで読むと、日本語が含まれるときに失敗します。

次の項目は、フックでidを直接指定していた前の版で確認しました。待機と起床のしくみは同じです。

- 1分のtimeoutをまたいでも起きない(Claude、Codex)
- 中断と `/clear` の後にも起きる(Claude)

## 要検討

- [ ] Codexのアプリが、使っていないセッションをいつ終了させるか
- [ ] Antigravityのアプリでの動作
