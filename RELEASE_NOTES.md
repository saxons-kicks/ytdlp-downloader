# PulseDL v2.1.0 — Transparent yt-dlp Studio

Aplicativo desktop moderno, transparente e multiplataforma em **Tauri v2 (Rust + TypeScript)** sobre `yt-dlp` e `FFmpeg`, mantendo o launcher CLI poliglota (`downloader.cmd`) corrigido como alternativa leve de terminal.

---

## Destaques da v2.1.0

- **Estúdio de Download Completo:** fluxo link-primeiro, detecção automática de Clipboard, drag-and-drop de URLs/`.txt`, suporte multi-plataforma (YouTube, Instagram, TikTok, X, Twitch, SoundCloud, Vimeo, Reddit+), pré-visualização com capa/duração/resoluções, **Inspetor de Streams Reais**, download de **Capa JPG avulsa**, **Timeline Visual de Capítulos**, 5 presets 1-clique + presets customizados do usuário, recorte (`+15s/+30s/+60s`), divisão por capítulos, GIF otimizado e **Raio-X do Comando `yt-dlp`**.
- **Suporte nativo a YouTube EJS:** injeção automática de `--remote-components ejs:github` e `--js-runtimes <deno|node|bun>:<path>` para resolver desafios JS (*n-challenge*) e evitar `HTTP 403 Forbidden`.
- **Fila Persistente com Pausa e Retomada (`--continue`):** sobrevive a reinicializações, com pausa/retomada individual e em lote, filtros por status e cancelamento encerrando toda a árvore de processos no Windows (`yt-dlp` + `ffmpeg`).
- **Estúdio FFmpeg Local:** comprimir para WhatsApp/Discord, extrair áudio (`MP3`/`M4A`/`OPUS`/`FLAC`/`WAV`), recortar trecho, converter para GIF com paleta Lanczos e remuxar instantaneamente para MP4 sem re-encodar.
- **Histórico, Limpeza Segura, Doctor & Configurações Avançadas:** estatísticas no Histórico, limpeza segura com prévia e envio para a Lixeira do SO, Doctor ao vivo na sidebar, SponsorBlock granular, `.srt` externo, templates de nome e subpastas por Plataforma/Canal, limite de banda, Proxy, Cookies do Navegador, Radar de Clipboard, minimizar para bandeja, 3 temas (*Escuro*, *Meia-Noite*, *Claro*), Log ao Vivo com filtro/busca (`Ctrl+L`), atalhos (`?`) e Backup/Restore JSON.
- **Responsividade Completa:** rolagem vertical/horizontal corrigida em janelas pequenas (a partir de `640×480`), sidebar rolável, barra superior compacta em janelas estreitas (`<= 740px`), modais roláveis e eliminação de overflow em URLs/banners/Log ao Vivo.

---

## Artefatos Windows x64 (SHA-256)

| Artefato | Tamanho | SHA-256 |
| :--- | ---: | :--- |
| `PulseDL-v2.1.0-windows-x64-portable.zip` | 3.552.136 bytes (~3,39 MB) | `B42485514A1CCEE7C70437470B93E1B695DE671B145AC79D69B8753DA4CAEF3E` |
| `PulseDL.exe` (standalone LTO + strip) | 8.671.232 bytes (~8,27 MB) | `78F8BF01B01E9BFF800AA8E71954D33DCB16B6B77C911234FA22D8619684ECD5` |

---

## Verificações Executadas

- `npm test` (Vitest): **8 passed, 0 failed** (exit code 0)
- `npm run build` (`tsc --noEmit && vite build`): **OK** (exit code 0)
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **27 passed, 0 failed** (exit code 0), incluindo teste E2E real das 5 operações no FFmpeg local
- `cargo clippy --offline --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: **0 warnings, 0 errors** (exit code 0)
- `npx tauri build --no-bundle -- --offline`: **OK** (exit code 0)
- `zipfile.ZipFile.testzip()`: **`None` (íntegro)**
