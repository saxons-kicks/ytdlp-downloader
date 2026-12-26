# PulseDL v2.1.0 — Transparent yt-dlp Studio

Um estúdio desktop moderno, transparente e multiplataforma para baixar, organizar e converter mídias com **Tauri v2 (Rust + TypeScript)**, `yt-dlp` e `FFmpeg` — mantendo também o script CLI poliglota (`downloader.cmd`) corrigido como alternativa leve de terminal.

---

## Principais Recursos (v2.1.0)

### 1. Estúdio de Download Intuitivo
- **Link primeiro + Clipboard + Drag & Drop:** detecta links de mídia no Clipboard, aceita arrastar/soltar URLs ou arquivos `.txt` em lote e suporta argumento direto pela linha de comando (`ytdlp-downloader.exe <url>`).
- **Multi-plataforma:** YouTube, Instagram, TikTok, X/Twitter, Twitch, SoundCloud, Vimeo, Reddit e centenas de outros sites suportados pelo `yt-dlp`.
- **Pré-visualização + Inspetor de Streams Reais:** exibe capa, canal, duração, resoluções reais, tabela de streams (`format_id`, codec de vídeo/áudio, FPS, tamanho) para travar um formato exato, botão **Baixar só Capa JPG**, lista de itens de playlist (limitada a 25 no preview para não travar em Mixes) e **Timeline Visual de Capítulos** clicável.
- **5 Presets 1-Clique + Presets Customizados do Usuário:**
  - *WhatsApp / Celular* (MP4 H.264 + AAC até 720p)
  - *Edição (Premiere / DaVinci)* (MP4 H.264 + AAC até 1080p)
  - *Música / Podcast / Carro* (MP3 alta qualidade + capa JPG quadrada + tags + `loudnorm`)
  - *Arquivo Definitivo (4K)* (MKV máxima qualidade + legendas + capa + anti-duplicata)
  - *Personalizado* (controle total + salvar seus próprios presets em 1 clique)
- **Recorte por Trecho, Capítulos & GIF:** `--download-sections` com atalhos `+15s / +30s / +60s`, `--split-chapters` e exportação de GIF otimizado via FFmpeg.
- **Raio-X do Comando:** inspecione e copie o comando `yt-dlp` exato antes de baixar.
- **Suporte nativo a YouTube EJS:** envia automaticamente `--remote-components ejs:github` e `--js-runtimes <deno|node|bun>:<path>` para evitar bloqueios `HTTP 403` / falhas de *n-challenge*.

### 2. Fila Persistente, Pausa/Retomada e Radar
- **Fila persistente (`queue.json`):** sobrevive a reinicializações, retomando downloads parciais com `--continue`.
- **Controles completos:** filtros (`Todos`, `Ativos`, `Pausados`, `Concluídos`, `Erros`), **Pausar Tudo**, **Retomar Pausados**, **Tentar Erros**, cancelamento encerrando toda a árvore de processos (`yt-dlp` + `ffmpeg` no Windows) e **Modo Radar de Clipboard**.

### 3. Estúdio FFmpeg Local
Transforme arquivos locais (ou envie direto da Fila/Histórico) sem baixar novamente:
- Comprimir para WhatsApp / Discord (`H.264 + AAC + faststart`);
- Extrair áudio (`MP3`, `M4A`, `OPUS`, `FLAC`, `WAV`);
- Recortar trecho por tempo;
- Converter vídeo/trecho em GIF com paleta Lanczos;
- Remuxar instantaneamente `.mkv`/`.webm` → `.mp4` sem re-encodar.

### 4. Histórico, Limpeza Segura, Doctor e Configurações Avançadas
- **Dashboard de Estatísticas** no Histórico (total de downloads, volume acumulado e plataforma mais usada).
- **Limpeza Segura:** prévia de arquivos e MB (incluindo temporários `.part`, `.ytdl` e fragmentos `.f401.mp4`) enviando para a **Lixeira do sistema** por padrão com proteção contra path traversal.
- **Doctor & Dependências:** diagnóstico ao vivo (também exibido na barra lateral) de `yt-dlp`, `FFmpeg`, `FFprobe`, runtime JS (`Deno`/`Node`/`Bun`), escrita na pasta e espaço em disco, com instalação/atualização em 1 clique.
- **Configurações Avançadas:** SponsorBlock por categoria, legendas automáticas + `.srt` externo, templates de nome e subpastas por Plataforma/Canal, limite de banda (`--limit-rate`), Proxy HTTP/SOCKS5, Cookies do Navegador (`Chrome`, `Edge`, `Firefox`, `Brave`, `Opera`, `Vivaldi`), minimizar para bandeja (`closeToTray`), abrir pasta ao concluir, som de conclusão, **3 temas** (*Escuro*, *Meia-Noite*, *Claro*), **Backup/Restore JSON** e **Log ao Vivo** (`Ctrl+L`) com filtro e busca.

---

## Como desenvolver, testar e compilar

### Pré-requisitos
- **Node.js** 18+ e `npm`
- **Rust** (`rustc` / `cargo`) e toolchain nativa do SO (no Windows: Visual Studio C++ Build Tools + WebView2)
- `yt-dlp` e `FFmpeg` (ou instale direto pelo painel **Doctor & Deps**)

### Comandos
```bash
# Instalar dependencias do frontend
npm install

# Rodar em modo desenvolvimento
npm run tauri dev

# Testes unitarios do frontend (Vitest)
npm test

# Type-check + build de producao do frontend
npm run build

# Testes unitarios e de integracao local (FFmpeg) do backend Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Lint estrito Rust
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings

# Build de producao standalone (sem instalador)
npx tauri build --no-bundle

# Build de producao completo com instaladores (NSIS / MSI)
npm run tauri build
```

---

## Uso do CLI legado (`downloader.cmd`)
- **Windows:** duplo clique em `downloader.cmd` ou `cmd /c downloader.cmd`.
- **Linux / macOS:** `bash downloader.cmd` (trampolim poliglota remove `\r` automaticamente).

---

## Atalhos de Teclado
- `Ctrl + 1..7` — Alterna entre as 7 abas
- `Ctrl + K` — Foca rapidamente o campo de link
- `Ctrl + L` — Expande / recolhe o Log ao Vivo
- `Shift + ?` — Abre o guia de atalhos
- `Esc` — Fecha modais
