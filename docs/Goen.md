# Goen 設計書

2026-12-22

## 目的

Goenは、Windowsに常駐してAIエージェントにNotifyを送るプログラムです。C#で作ります。将来はMCPサーバーになり、通信機能を持ちます。

Notifyを受け取る側は[Goen-wait](Goen-wait.md)です。エージェントの起動に合わせてGoen-waitを常駐させる方法は、[Goen-waitの常駐](Goen-wait-hooks.md)にまとめています。

```mermaid
flowchart LR
    G["Goen(常駐)"] -->|Notify| W["Goen-wait(使い切り)"]
    W -->|終了| A["AIエージェント"]
```

## Notifyの送信

名前付き自動リセットイベントを立てます。名前と種類は[Goen-waitの通信方式](Goen-wait.md#通信方式)で定めています。

```csharp
// 起動時に開き、Goenが終了するまで保持する
var notify = new EventWaitHandle(false, EventResetMode.AutoReset, @"Local\goen-" + id);
notify.Set(); // Notify
```

- **イベントを開いたまま保持します。** イベントは、開いているプロセスがなくなると消えます。送信のたびに開閉すると、Goen-waitがいない間のNotifyは失われます。
- **Goen-waitと同じ利用者、同じログオンセッションで動かします。** `Local\` の名前はセッションごとに別です。Windowsサービスにする場合は、名前とアクセス権の再設計が必要です。
- **Goenが異常終了すると、未受信のNotifyは失われます。** Goen-waitが待機中なら、Goenを再起動すれば同じイベントで続けられます。

## これから決めること

- [ ] Notifyのきっかけ。送り先のidは、[エージェントが登録したもの](Goen-wait-hooks.md#使い方)を使う
- [ ] Goenの起動と終了のしかた
- [ ] MCPの接続方式。複数のエージェントから使うならHTTPが自然。stdioではエージェントごとに別のGoenが起動する
- [ ] Notifyとあわせて、内容を伝える方法
