# Goen-waitの常駐

2026-12-22

エージェントの起動に合わせて、[Goen-wait](Goen-wait.md)を必ず常駐させる方法です。エージェントへの指示ではなく、フックで起動します。

## 結論

| エージェント | 方法 | 常駐の開始 | 確認 |
| --- | --- | --- | --- |
| **Claude Code** | `asyncRewake` フック | 起動直後 | 動作を確認済み |
| **Codex** | `async` フックと `codex queue` | **最初の入力の後** | 動作を確認済み。画面上では未確認 |
| **Antigravity(アプリ)** | サイドカーと `agentapi` | アプリの起動時 | **未検証**。公式仕様に基づく案 |
| **Antigravity(CLI、IDE)** | `Stop` フック | 最初の作業の後 | **未検証**。制限が多く、すすめない |

Goen-waitの終了だけで起きるのはClaude Codeだけです。ほかは、Notifyを受けたスクリプトがエージェントにメッセージを送ります。

## 共通の準備

1. `C:\Tools\goen` に `goen-wait.exe` と、以下のスクリプトを置きます。PowerShell 7(`pwsh`)が必要です。
2. エージェントを起動する前に、環境変数 `GOEN_ID` を設定します。**エージェントごとに別の値**にします。同じ値だと、後から起動した側だけがNotifyを受け取ります。

```powershell
$env:GOEN_ID = 'my-agent'
```

`GOEN_ID` がなければ、フックは何もせずに終わります。ふだんの利用には影響しません。

timeout(9分)はスクリプトの中で繰り返すので、エージェントは起きません。利用量も増えません。

## Claude Code

`asyncRewake` を付けたフックは裏で動き、終了コード2で終わると、待機中のエージェントを起こします。Goen-waitの終了コードは意味が違うので、スクリプトで変換します。

`C:\Tools\goen\claude.ps1`

```powershell
$id = $env:GOEN_ID
if (!$id) { exit 0 }
do { & "$PSScriptRoot\goen-wait.exe" $id } while ($LASTEXITCODE -eq 2)
switch ($LASTEXITCODE) {
    0 { [Console]::Error.WriteLine('Goen notified you. Check all pending work and handle it; if there is none, stop.'); exit 2 }
    3 { exit 0 }
    default { exit 1 }
}
```

`%USERPROFILE%\.claude\settings.json`

```json
{
  "env": { "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP": "1000000" },
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "pwsh.exe",
      "args": ["-NoProfile", "-File", "C:\\Tools\\goen\\claude.ps1"], "asyncRewake": true, "timeout": 604800 }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "pwsh.exe",
      "args": ["-NoProfile", "-File", "C:\\Tools\\goen\\claude.ps1"], "asyncRewake": true, "timeout": 604800 }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "pwsh.exe",
      "args": ["-NoProfile", "-File", "C:\\Tools\\goen\\claude.ps1"], "asyncRewake": true, "timeout": 604800 }] }]
  }
}
```

- **3つのフックが必要です。** `SessionStart` は起動直後から待つため、`Stop` は作業後に待ち直すため、`UserPromptSubmit` は中断(Esc)で `Stop` が動かなかったときに待ち直すためです。重なっても、Goen-waitが新しい方に引き継ぎます。
- **CLAUDE_CODE_STOP_HOOK_BLOCK_CAP は必須です。** 既定では、ツールを使わない起床が続くと、10回目から起きなくなりました。この上限は、ほかの `Stop` フックにも適用されます。
- **timeout** は7日(604800秒)です。既定の600秒では、10分で待機が終わります。
- **終了時に `goen-wait.exe` が最長9分残ります。** その間に届いたNotifyは失われます。同じidでエージェントを起動し直せば、すぐに引き継ぎます。

## Codex

Codexのフックは `async` で裏で動かせますが、[終わっても新しいターンは始まりません](https://learn.chatgpt.com/docs/hooks)。そこで、フックをセッションの間ずっと動かし、Notifyのたびに `codex queue` でメッセージを送ります。

`C:\Tools\goen\codex.ps1`

```powershell
$id = $env:GOEN_ID
if (!$id) { exit 0 }
$session = ([Console]::In.ReadToEnd() | ConvertFrom-Json).session_id
while ($true) {
    & "$PSScriptRoot\goen-wait.exe" $id
    switch ($LASTEXITCODE) {
        0 { codex queue --thread $session --message 'Goen notified you. Check all pending work and handle it; if there is none, stop.' | Out-Null }
        2 { }
        3 { exit 0 }
        default { exit 1 }
    }
}
```

`%USERPROFILE%\.codex\hooks.json`

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "pwsh",
      "commandWindows": "pwsh -NoProfile -File \"C:\\Tools\\goen\\codex.ps1\"", "async": true, "timeout": 604800 }] }]
  }
}
```

- **最初に1回、フックの承認が必要です。** CodexのCLIで `/hooks` を開いて承認します。承認するまでフックは動きません。設定を変えたときも、もう一度承認します。
- **最初の入力までは常駐しません。** Codexは `SessionStart` フックを、最初のターンの中で動かすためです。
- **起きるまでに最大約10秒かかります。** Codexが約10秒ごとにメッセージを確認するためです。
- **中断(Esc)した後は、次に入力するまで伝わりません。** メッセージは残り、次の入力の後に伝わります。
- `codex queue` にはCodex 0.149.0以降が必要です。

## Antigravity

**この節は未検証です。** 公式文書だけに基づいています。

Antigravityの[フック](https://antigravity.google/docs/hooks.md)には、裏で動かす機能も、待機中のエージェントを起こす機能もありません。

### アプリ: サイドカー

[サイドカー](https://antigravity.google/docs/sidecars.md)は、アプリが自動で起動し、終了しても再起動するプログラムです。エージェントの判断は入りません。ここでGoen-waitを回し、Notifyのたびに `agentapi` で会話にメッセージを送ります。送り先の会話は、フックで記録しておきます。

`C:\Tools\goen\antigravity-sidecar.ps1`

```powershell
param([string]$Id)
while ($true) {
    & "$PSScriptRoot\goen-wait.exe" $Id
    switch ($LASTEXITCODE) {
        0 { agentapi send-message (Get-Content "$PSScriptRoot\antigravity-conversation.txt") 'Goen notified you. Check all pending work and handle it; if there is none, stop.' }
        2 { }
        default { exit 1 }
    }
}
```

`C:\Tools\goen\antigravity-hook.ps1`

```powershell
$conversation = ([Console]::In.ReadToEnd() | ConvertFrom-Json).conversationId
Set-Content "$PSScriptRoot\antigravity-conversation.txt" $conversation
'{}'
```

`%USERPROFILE%\.gemini\config\sidecars\goen\sidecar.json`

```json
{ "command": "pwsh", "args": ["-NoProfile", "-File", "C:\\Tools\\goen\\antigravity-sidecar.ps1", "my-agent"], "restart_policy": "always" }
```

`%USERPROFILE%\.gemini\config\config.json`(既存の内容に加える)

```json
{ "sidecars": { "goen": { "enabled": true } } }
```

`%USERPROFILE%\.gemini\config\hooks.json`

```json
{ "goen": { "PreInvocation": [{ "type": "command", "command": "pwsh -NoProfile -File C:\\Tools\\goen\\antigravity-hook.ps1" }] } }
```

- idは `GOEN_ID` ではなく、`sidecar.json` に書きます。サイドカーはアプリに1つなので、最後に使った会話だけが起きます。
- 一度も会話していない間は、送り先がないためNotifyは伝わりません。
- **利用規約に注意が必要です。** [公式フォーラムの回答](https://discuss.ai.google.dev/t/supported-automation-into-an-existing-antigravity-conversation-on-a-consumer-plan/188220)(Googleの担当者と思われる)によると、個人向けプランでは、ほかのAIエージェントからの指示をサイドカーで中継できません。Claude CodeやCodexをきっかけにNotifyを送る場合は、先に確認してください。

### CLIとIDE: Stopフック

CLIはサイドカーに対応していません。IDEが対応しているかは、公式文書では確認できませんでした。代わりに、`Stop` フックの中でGoen-waitを待ち、Notifyが来たら `{"decision":"continue","reason":"..."}` を返す方法があります。次の理由から、すすめません。

- 待つ間、作業は終わっていない扱いになる。その間に入力や中断ができるかは不明
- 続けて再開できる回数に上限がある(CLIは既定で10回)
- 最初の作業が終わるまで待機が始まらず、中断した後の動作も不明
- フックの制限時間は既定で30秒。長くできるが、上限は不明

## 検証結果

Claude CodeとCodexは、模擬APIと隔離した設定を使い、画面のないモードで確認しました。

| 確認項目 | Claude Code 2.1.354 | Codex 0.154.0 |
| --- | --- | --- |
| 最初の入力の前に起きる | 起きた(0.2秒) | 常駐しない |
| 待機中に続けて起きる | 12回とも起きた(約0.1秒) | 2回とも起きた(2.3秒、9.4秒) |
| 作業中のNotify | 作業後に伝わった | 未確認 |
| 上限を変えない場合 | 10回目から起きない | 上限は見つかっていない |
| 中断した後 | 未確認 | 次の入力の後に伝わった |
| 終了後に残るプロセス | `goen-wait.exe` が残る | 残らない |

## 要検討

- [ ] **終了後に残る `goen-wait.exe`。** 起動元のプロセスが終わったらGoen-waitも終わるようにすれば、Claude Codeでも残らず、その間のNotifyも失われない
- [ ] Claude Codeの対話画面で、中断と `/clear` の後に起きるか
- [ ] Codexのデスクトップアプリ、IDE拡張、対話画面で起きるか
- [ ] Antigravityの全体の動作
