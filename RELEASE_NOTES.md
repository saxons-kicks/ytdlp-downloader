# PulseDL v2.1.1 — Bilingual Desktop Release (EN / PT-BR)

🇺🇸 **English** · 🇧🇷 **Português (Brasil)**

---

## What's New in v2.1.1

### 🇺🇸 English
- **Full Runtime Bilingual UI (`EN` / `PT-BR`):** instant 1-click `EN / PT` language switcher in the sidebar footer and a persistent **Language** selector in Settings (`config.json` `language` field, defaulting to `"en"` with full backward compatibility).
- **100% Translation Key Parity Verified:** new automated Vitest suite (`src/i18n.test.ts`) guaranteeing zero missing or empty keys between English and Portuguese.
- **Showcase Bilingual Documentation:** revamped `README.md` (English international standard with badges, Mermaid architecture diagram, presets/shortcuts tables, and collapsible troubleshooting FAQ) plus mirrored `README.pt-BR.md`.
- Includes all **v2.1.0** studio features: YouTube EJS auto-solver (`--remote-components ejs:github --js-runtimes`), persistent Pause/Resume queue (`--continue`), Local FFmpeg Studio (5 offline tools), Real Stream Inspector, Chapter Timeline, Command X-Ray, 3 themes, and responsive layout down to `640×480`.

### 🇧🇷 Português (Brasil)
- **Interface 100% Bilíngue em Tempo Real (`EN` / `PT-BR`):** botão rápido `EN / PT` no rodapé da barra lateral e seletor persistente de **Idioma** nas Configurações (`language` salvo em `config.json`, com retrocompatibilidade).
- **Paridade 100% Testada:** nova suíte Vitest (`src/i18n.test.ts`) garantindo nenhuma chave faltante ou vazia entre Inglês e Português.
- **Documentação Bilíngue Renovada:** novo `README.md` em inglês (padrão open-source com badges, diagrama Mermaid, tabelas de presets/atalhos e FAQ recolhível) espelhado em `README.pt-BR.md`.

---

## Windows x64 Artifacts (SHA-256)

| Artifact | Size | SHA-256 |
| :--- | ---: | :--- |
| `PulseDL-v2.1.1-windows-x64-portable.zip` | 3,567,074 bytes (~3.40 MB) | `C7DD1D467D0A1EF637691FF0A879F9F109BD1AC2CA14A3415329C247166932B4` |
| `PulseDL.exe` (standalone LTO + strip) | 8,681,984 bytes (~8.28 MB) | `1641126FAFA61C746514E313A395652452F9D9D7E92D2FF10F1CBBA5CF7C7547` |

---

## Verification Summary

- `npm test` (Vitest): **10 passed, 0 failed** (8 `utils.test.ts` + 2 `i18n.test.ts`)
- `npm run build` (`tsc --noEmit && vite build`): **OK** (exit code 0)
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **27 passed, 0 failed** (including real local FFmpeg E2E tests)
- `cargo clippy --offline --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: **0 warnings, 0 errors**
- `npx tauri build --no-bundle -- --offline`: **OK** (exit code 0)
- `zipfile.ZipFile.testzip()`: **`None` (intact)**
