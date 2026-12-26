# Changelog

All notable changes to **PulseDL (ytdlp-downloader)** are documented in this file. / Todas as mudanças notáveis do projeto são documentadas aqui.

## [2.1.1] - 2026-12-26

### Added / Adicionado
- **Full Bilingual Support (English & Português BR):**
  - Runtime i18n engine (`src/i18n.ts`) with instant 1-click `EN / PT` switcher in the sidebar footer and a persistent **Language / Idioma** selector in Settings (`config.json` `language` field, defaulting to `"en"` with backward compatibility).
  - Automated key-parity tests (`src/i18n.test.ts`) guaranteeing 100% parity between English and Portuguese dictionaries.
  - Bilingual repository documentation: `README.md` (English standard) and `README.pt-BR.md` (Português BR) cross-linked at the top.

## [2.1.0] - 2026-12-25

### Adicionado
- **Fila Persistente com Pausa e Retomada (`--continue`):** a fila é salva automaticamente em `queue.json` na pasta de dados do SO; downloads interrompidos são restaurados como `Pausado` para retomada sem perder bytes parciais (`.part`), com controles individuais e globais (**Pausar Tudo**, **Retomar Pausados**, **Tentar Erros** e filtros por status).
- **Estúdio FFmpeg Local:** nova aba dedicada para transformar arquivos locais (`.mp4`, `.mkv`, `.webm`, `.mov`, `.mp3`, etc.):
  - Comprimir para WhatsApp / Discord (MP4 H.264 `yuv420p` + AAC + `faststart`, até 720p);
  - Extrair áudio (`MP3`, `M4A`, `OPUS`, `FLAC`, `WAV`);
  - Recortar trecho (`MM:SS` / `HH:MM:SS`);
  - Converter vídeo/trecho para GIF com paleta otimizada (`palettegen`/`paletteuse`);
  - Remuxar instantaneamente para MP4 sem perda (`-c copy`).
- **Inspetor de Streams Reais & Capa Avulsa:** pré-visualização agora lista streams reais disponíveis (`format_id`, resolução, FPS, `vcodec`, `acodec`, tamanho) permitindo travar um stream específico e baixar somente a thumbnail em alta resolução (`JPG`) em 1 clique.
- **Timeline Visual de Capítulos & Atalhos de Recorte:** barra proporcional de capítulos clicáveis + botões `+15s`, `+30s` e `+60s` para agilizar clipes e GIFs.
- **Raio-X do Comando (`yt-dlp`):** visualize e copie o comando exato montado pelo PulseDL antes de iniciar o download.
- **Presets Customizados do Usuário:** salve suas próprias combinações como cartões de 1 clique.
- **Nomenclatura, Subpastas e Rede Avançada:** templates prontos (`Canal - Título`, `Título (Canal)`, `Data - Canal - Título`, `Somente Título`, `Customizado`), organização automática por Plataforma ou Canal, limite de banda (`--limit-rate`), Proxy HTTP/SOCKS5 validado, categorias granulares do SponsorBlock e opção de salvar legenda `.srt` externa.
- **Automação Desktop & Backup Portável:** minimizar para bandeja ao fechar (`closeToTray`), abrir pasta ao concluir, som discreto de conclusão via Web Audio, Dashboard de Estatísticas no Histórico, indicador de saúde ao vivo na sidebar, filtro/busca no Log ao Vivo, 3 temas (*Escuro*, *Meia-Noite OLED*, *Claro*), modal de atalhos (`?`) e Exportar/Importar Backup `.json`.
- **Perfil Release Otimizado:** `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`.

### Corrigido
- **YouTube `HTTP Error 403: Forbidden` / EJS:** injeção automática de `--remote-components ejs:github` e `--js-runtimes <deno|node|bun>:<path>` nos downloads, no `probe` e no `downloader.cmd`, além de diagnóstico dedicado em `errors.rs`.
- **Estabilidade do DOM no Frontend:** atualizações incrementais para Log ao Vivo, Fila, Histórico e Toast eliminando perda de foco/texto/scroll durante downloads ativos.
- **Cancelamento no Windows sem vazamento de `ffmpeg.exe`:** encerramento da árvore de processos via `taskkill /PID <pid> /T /F`.
- **Limpeza Segura no Windows (`trash::delete`):** remoção do prefixo verbatim `\\?\` após validação de path traversal para compatibilidade com a Lixeira do Windows.
- **Capa quadrada no preset Música e compatibilidade WebP:** adicionado `--convert-thumbnails jpg` e filtro validado `crop=min(iw\,ih):min(iw\,ih)`.
- **Archive silencioso:** detecção explícita de vídeos já registrados no `download-archive.txt` + botão **Limpar Anti-Duplicata** nas Configurações.
- **Responsividade e rolagem em janelas pequenas:** corrigido o bloqueio de scroll vertical (`min-height: 0`, `grid-template-rows: minmax(0, 1fr)`, `flex-shrink: 0` nos cards, scroll na sidebar e modais roláveis), eliminado overflow horizontal em URLs/banners/limpeza/Log ao Vivo, adicionado layout compacto em barra superior para janelas estreitas (`<= 740px`) e reduzido o tamanho mínimo da janela para `640×480`.
- **Preview em playlists/mixes enormes:** limite `--playlist-end 25` na pré-visualização para evitar timeout.

## [2.0.0] - 2026-12-25

### Adicionado
- Aplicativo Desktop multiplataforma em **Tauri v2 (Rust + TypeScript)** com núcleo desacoplado (`src-tauri/src/core/`), 5 presets inteligentes, fila assíncrona, pré-visualização, recorte/GIF, Radar de Clipboard, Cookies do navegador, Histórico, Limpeza Segura, Doctor & Deps e Log ao Vivo.
- Suíte de testes automatizados (`cargo test` + `vitest`) e correções P0 no script poliglota legado `downloader.cmd`, `.gitignore` e `.gitattributes`.
