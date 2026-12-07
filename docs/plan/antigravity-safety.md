# Antigravity in ND

ND Chat runs the installed Antigravity CLI as a dedicated coding engine. The official runtime owns authentication, tools, and session execution. For model inference in ND Router, configure Google AI Studio with a Gemini API key.

ND Router rejects Antigravity provider creation and testing. On upgrade it disables legacy Antigravity providers before resolving requests, including combo, round-robin, and fallback requests. Old approval tokens have no effect. ND retires its local OAuth credential files during startup. Users manage their Google authorization through their Google account.

Google permits invoking the unmodified harness through supported interfaces, including headless operation and ACP. Section 6 prohibits using Antigravity credentials outside the runtime, repurposing the harness as a raw inference backend, and sharing individual entitlements. [Antigravity terms](https://antigravity.google/terms/) · [Antigravity FAQ](https://antigravity.google/docs/faq/)
