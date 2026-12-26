<div align="center">

# PulseDL

### Estúdio Desktop Transparente de Mídia com `yt-dlp`, `FFmpeg` e `Tauri v2`

[![Release](https://img.shields.io/github/v/release/saxons-kicks/ytdlp-downloader?style=for-the-badge&color=06b6d4)](https://github.com/saxons-kicks/ytdlp-downloader/releases/latest)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-6366f1?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-Core-f97316?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-Vite-3178c6?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Platforms](https://img.shields.io/badge/SO-Windows%20%7C%20Linux%20%7C%20macOS-22c55e?style=for-the-badge)](#inicio-rapido)

<p>
  <a href="./README.md">🇺🇸 English</a> &nbsp;•&nbsp;
  <strong>🇧🇷 Português (Brasil)</strong>
</p>

<p>
  <a href="https://github.com/saxons-kicks/ytdlp-downloader/releases/latest"><strong>⬇️ Baixar Última Release</strong></a> &nbsp;·&nbsp;
  <a href="#recursos">Recursos</a> &nbsp;·&nbsp;
  <a href="#presets-inteligentes">Presets</a> &nbsp;·&nbsp;
  <a href="#arquitetura">Arquitetura</a> &nbsp;·&nbsp;
  <a href="#desenvolvimento-e-testes">Desenvolvimento</a> &nbsp;·&nbsp;
  <a href="./CHANGELOG.md">Changelog</a>
</p>

</div>

---

## Por que o PulseDL?

A maioria das interfaces para `yt-dlp` ou esconde tudo numa caixa-preta ou obriga você a decorar dezenas de flags no terminal. O **PulseDL** entrega um estúdio desktop nativo e leve em **Tauri v2** (~8 MB no executável standalone de release) mantendo **transparência total**:

- **Zero caixa-preta:** abra o **Raio-X do Comando** antes de baixar ou expanda o **Log ao Vivo (`Ctrl+L`)** a qualquer momento para ver o comando real de `yt-dlp` / `FFmpeg` e sua saída ao vivo.
- **Pronto para uso real:** presets de 1 clique para WhatsApp, edição no Premiere/DaVinci, Música/Carro e Arquivo 4K — além dos seus próprios presets customizados salvos.
- **Pronto para YouTube EJS:** envia automaticamente `--remote-components ejs:github` e detecta runtimes JS locais (`Deno` / `Node` / `Bun`) via `--js-runtimes` para resolver desafios JS do YouTube e evitar `HTTP 403 Forbidden`.
- **100% Bilíngue:** alterne entre **Inglês** e **Português (Brasil)** em 1 clique dentro do próprio app (`EN / PT`) e na documentação.
- **CLI clássico preservado:** continua incluindo o script poliglota `downloader.cmd` corrigido (Windows Batch + Linux/macOS Bash) para quem prefere terminal puro.

---

## Início Rápido

### Opção 1 — Release Desktop Portável (Windows x64)
1. Baixe `PulseDL-v2.1.1-windows-x64-portable.zip` (ou o `PulseDL.exe` standalone) em [**GitHub Releases**](https://github.com/saxons-kicks/ytdlp-downloader/releases/latest).
2. Extraia e abra o `PulseDL.exe`.
3. Se precisar, abra **Doctor & Deps** para instalar ou atualizar `yt-dlp` e `FFmpeg` em 1 clique.

### Opção 2 — Compilar do Código-Fonte (Windows / Linux / macOS)
```bash
git clone https://github.com/saxons-kicks/ytdlp-downloader.git
cd ytdlp-downloader
npm install
npm run tauri dev
```

### Opção 3 — CLI Poliglota Legado (`downloader.cmd`)
- **Windows:** duplo clique em `downloader.cmd` ou `cmd /c downloader.cmd`.
- **Linux / macOS:** `bash downloader.cmd` (o trampolim poliglota remove `\r` automaticamente em tempo de execução).

---

## Recursos

| Área | Funcionalidades |
| :--- | :--- |
| **Estúdio de Download** | Fluxo link-primeiro, detecção de URL no Clipboard, arrastar e soltar links ou `.txt` em lote, abertura por CLI (`PulseDL.exe <url>`), badges multi-plataforma (YouTube, Instagram, TikTok, X, Twitch, SoundCloud, Vimeo, Reddit e mais) |
| **Pré-visualização & Streams** | Consulta rápida (`--flat-playlist --playlist-end 25`), capa, duração, **Inspetor de Streams Reais** (`format_id`, codecs, FPS, tamanho), **Baixar só Capa JPG** e **Timeline Visual de Capítulos** clicável |
| **Recorte & GIFs** | Recorte por tempo (`--download-sections`) com botões rápidos `+15s / +30s / +60s`, `--split-chapters` e exportação de GIF otimizado com paleta via FFmpeg |
| **Fila Persistente** | Sobrevive a reinicializações (`queue.json`), **Pausar / Retomar (`--continue`)** individual e em lote, **Tentar Erros**, filtros por status e encerramento completo da árvore de processos no Windows (`yt-dlp` + `ffmpeg`) |
| **Estúdio FFmpeg Local** | Transforme arquivos locais offline: compressão H.264 para WhatsApp/Discord, extração de áudio (`MP3/M4A/OPUS/FLAC/WAV`), recorte de trecho, GIF com paleta Lanczos e remux instantâneo para MP4 (`-c copy`) |
| **Automação & Rede** | **Modo Radar de Clipboard** opcional (alerta ou auto-enfileira), Cookies do Navegador (`Chrome/Edge/Firefox/Brave/Opera/Vivaldi`), SponsorBlock por categoria, legenda `.srt` externa, `--limit-rate`, `--proxy` HTTP/SOCKS5, templates de nome e subpastas por Plataforma/Canal |
| **Limpeza Segura & Histórico** | Histórico pesquisável com **Dashboard de Estatísticas**, prévia de arquivos/MB na Limpeza Segura (incluindo temporários `.part`, `.ytdl` e fragmentos `.f401.mp4`) enviando para a **Lixeira do SO** com proteção contra path traversal |
| **Acabamento Desktop** | Layout responsivo até `640×480`, **3 Temas** (*Escuro*, *Meia-Noite OLED*, *Claro*), troca de idioma **EN / PT-BR** ao vivo, Bandeja do Sistema (`closeToTray`), som discreto ao concluir, **Backup/Restore JSON** e filtros no Log ao Vivo |

---

## Presets Inteligentes

| Preset | Saída | Ideal Para | Detalhes Técnicos |
| :--- | :--- | :--- | :--- |
| **WhatsApp / Celular** | MP4 (`H.264 + AAC`, `<= 720p`) | Compartilhar no celular, WhatsApp e Telegram | Container MP4 universal, metadados e capa JPG |
| **Edição de Vídeo** | MP4 (`H.264 + AAC`, `<= 1080p`) | Premiere Pro, DaVinci Resolve, CapCut | Evita codecs AV1/Opus problemáticos em timelines de edição |
| **Música / Podcast / Carro** | MP3 (V0 máxima) | Som automotivo, bibliotecas musicais e podcasts | Capa JPG quadrada cortada, tags ID3, capítulos e `-af loudnorm` |
| **Arquivo Definitivo (4K)** | MKV (Máxima Original) | Guardar vídeos em qualidade 4K/AV1/VP9 real | Streams originais, legendas embutidas, capa e anti-duplicata `--download-archive` |
| **Personalizado + Meus Presets** | Qualquer | Controle total e perfis reutilizáveis | Escolha livre de container/resolução/áudio + salvar presets próprios em 1 clique |

---

## Arquitetura

O PulseDL separa o **núcleo Rust** puro e testado da camada **IPC Tauri v2** e da interface **TypeScript + Vite** sem frameworks pesados:

```mermaid
flowchart LR
    UI["Interface Frontend (TypeScript + Vite)\n7 Telas · i18n EN/PT-BR · Log ao Vivo"]
    IPC["Tauri v2 IPC & Shell Desktop\nBandeja · Radar · Diálogos Nativos · Backup"]
    Core["Núcleo Rust Desacoplado (src-tauri/src/core)\nurl · presets · args · config · probe · queue · media_tools · cleanup · doctor"]
    Tools["Motores de Mídia Externos\nyt-dlp (+ EJS/Node/Deno) · FFmpeg / FFprobe"]
    Storage["App-Data do Sistema\nconfig.json · queue.json · history.json · download-archive.txt"]

    UI <-->|"invoke() e eventos"| IPC
    IPC --> Core
    Core --> Tools
    Core <--> Storage
```

---

## Atalhos de Teclado

| Atalho | Ação |
| :--- | :--- |
| `Ctrl + 1` .. `Ctrl + 7` | Alterna entre todas as 7 abas |
| `Ctrl + K` | Foca imediatamente o campo de link |
| `Ctrl + L` | Expande / recolhe o Log ao Vivo |
| `Shift + ?` | Abre o guia de atalhos de teclado |
| `Esc` | Fecha o modal aberto |

---

## Desenvolvimento e Testes

### Pré-requisitos
- **Node.js** 18+ e `npm`
- **Rust** (`rustc` / `cargo`) + toolchain nativa do SO (Windows: Visual Studio C++ Build Tools + WebView2)
- `yt-dlp` e `FFmpeg` (ou instale direto pelo painel **Doctor & Deps**)

### Comandos
```bash
# Instalar dependências do frontend
npm install

# Rodar em modo desenvolvimento desktop
npm run tauri dev

# Testes unitários do frontend (Vitest: utils + paridade i18n EN/PT-BR)
npm test

# Type-check + build de produção do frontend
npm run build

# Testes unitários Rust + teste E2E real do Estúdio FFmpeg local
cargo test --manifest-path src-tauri/Cargo.toml

# Lint estrito Rust
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings

# Compilar executável standalone otimizado (LTO + strip)
npx tauri build --no-bundle

# Compilar release completa com instaladores do SO (NSIS / MSI / DMG / AppImage)
npm run tauri build
```

---

## Solução Rápida de Problemas

<details>
<summary><strong>YouTube retornando <code>HTTP Error 403: Forbidden</code> ou aviso de desafio JS</strong></summary>

1. Abra **Doctor & Deps** e verifique se o `yt-dlp` está atualizado e se um **JS Runtime** (`Deno`, `Node` ou `Bun`) foi detectado.
2. O PulseDL envia automaticamente `--remote-components ejs:github --js-runtimes <runtime>:<path>`.
3. Se o YouTube exigir login ou verificação de idade (+18), ative **Cookies do Navegador** em **Configurações → Cookies** (`Chrome`, `Edge`, `Firefox`, `Brave`, etc.).

</details>

<details>
<summary><strong>Falha ao extrair áudio, unir MP4 ou gerar GIF</strong></summary>

Confirme que o **FFmpeg** está instalado e detectado em **Doctor & Deps**. No Windows, basta clicar em **Instalar FFmpeg** direto dentro do app (usa WinGet).

</details>

<details>
<summary><strong>Um vídeo já baixado antes está sendo pulado na hora</strong></summary>

Com **Anti-Duplicata (Archive)** ou o preset *Arquivo Definitivo* ativo, o `yt-dlp` ignora vídeos já gravados em `download-archive.txt`. Use o botão **Limpar Anti-Duplicata** em **Configurações** caso queira baixar novamente.

</details>
