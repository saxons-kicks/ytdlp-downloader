:; exec bash -c 'tr -d "\r" < "$1" | sed -n "/^#__BASH_START__$/,\$p" | bash -s -- "${@:2}"' _ "$0" "$@"; #
@echo off
goto :BATCH

#__BASH_START__
#!/usr/bin/env bash
set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || pwd)"
OPT_SPONSOR="N"
OPT_SUBS="N"
OPT_AUTO_SUBS="N"
OPT_METADATA="S"
SAVED_OUTDIR=""
SAVED_PLAYLIST=""

resolve_ytdlp_bash() {
    if [ -x "$SCRIPT_DIR/yt-dlp" ]; then
        YTDLP_EXEC="$SCRIPT_DIR/yt-dlp"
    elif [ -x "/usr/local/bin/yt-dlp" ]; then
        YTDLP_EXEC="/usr/local/bin/yt-dlp"
    elif command -v yt-dlp >/dev/null 2>&1; then
        YTDLP_EXEC="$(command -v yt-dlp)"
    else
        YTDLP_EXEC=""
    fi
}

install_ffmpeg_unix() {
    if [[ "${OSTYPE:-}" == "darwin"* ]]; then
        if command -v brew >/dev/null 2>&1; then
            brew install ffmpeg
            return $?
        fi
        echo "[!] Homebrew nao encontrado. Instale em https://brew.sh"
        return 1
    fi
    if command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update -qq && sudo apt-get install -y ffmpeg
    elif command -v dnf >/dev/null 2>&1; then
        sudo dnf install -y ffmpeg
    elif command -v pacman >/dev/null 2>&1; then
        sudo pacman -Sy --noconfirm ffmpeg
    elif command -v zypper >/dev/null 2>&1; then
        sudo zypper install -y ffmpeg
    elif command -v apk >/dev/null 2>&1; then
        sudo apk add ffmpeg
    else
        echo "[!] Gerenciador de pacotes nao detectado. Instale o FFmpeg manualmente."
        return 1
    fi
}

cleanup_files_bash() {
    local dir="$1"
    shift
    local patterns=("$@")
    local files=()
    shopt -s nullglob
    local pat
    for pat in "${patterns[@]}"; do
        for f in "$dir"/$pat; do
            [ -f "$f" ] && files+=("$f")
        done
    done
    shopt -u nullglob

    if [ "${#files[@]}" -eq 0 ]; then
        echo "[INFO] Nenhum arquivo correspondente encontrado em: $dir"
        return 0
    fi

    echo "[PREVIA] ${#files[@]} arquivo(s) encontrado(s) em $dir:"
    local i
    for ((i=0; i<${#files[@]} && i<15; i++)); do
        echo "  - $(basename "${files[$i]}")"
    done
    if [ "${#files[@]}" -gt 15 ]; then
        echo "  ... e mais $((${#files[@]} - 15)) arquivo(s)."
    fi
    read -r -p "Confirmar exclusao permanente destes ${#files[@]} arquivo(s)? (S/N): " confirm
    if [[ "$confirm" =~ ^[SsYy]$ ]]; then
        rm -f -- "${files[@]}"
        echo "[OK] ${#files[@]} arquivo(s) removido(s)."
    else
        echo "[INFO] Limpeza cancelada."
    fi
}

while true; do
    clear
    echo "=================================================="
    echo "       DOWNLOADER DE VIDEOS (YT-DLP CLI)          "
    echo "=================================================="
    echo " (Dica: para a versao Desktop completa, use o app Tauri)"
    echo ""
    echo "[1] Baixar Videos / Musicas"
    echo "[2] Limpeza Segura (Previa + Confirmacao)"
    echo "[3] Configuracoes (SponsorBlock, Legendas, etc.)"
    echo "[4] Gerenciar Dependencias (yt-dlp, FFmpeg)"
    echo "[5] Atualizar yt-dlp"
    echo "[6] Sair"
    echo ""
    read -r -p "Escolha uma opcao (1-6): " opcao

    case "$opcao" in
        1)
            clear
            echo "--- AREA DE DOWNLOAD ---"
            resolve_ytdlp_bash
            if [ -z "$YTDLP_EXEC" ]; then
                echo "[!] yt-dlp NAO ENCONTRADO."
                read -r -p "Deseja instalar o yt-dlp em '/usr/local/bin'? (S/N): " install_yt
                if [[ "$install_yt" =~ ^[SsYy]$ ]]; then
                    sudo curl -fL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp" -o /usr/local/bin/yt-dlp && sudo chmod a+rx /usr/local/bin/yt-dlp
                    resolve_ytdlp_bash
                fi
                if [ -z "$YTDLP_EXEC" ]; then
                    echo "[!] yt-dlp indisponivel."
                    read -r -p "Pressione ENTER para voltar ao menu..." _
                    continue
                fi
            else
                echo "[OK] yt-dlp: $YTDLP_EXEC"
            fi

            HAS_FFMPEG="N"
            FFMPEG_BIN=""
            if command -v ffmpeg >/dev/null 2>&1 && command -v ffprobe >/dev/null 2>&1; then
                HAS_FFMPEG="S"
                FFMPEG_BIN="$(command -v ffmpeg)"
                echo "[OK] FFmpeg/FFprobe detectados."
            else
                echo "[!] FFmpeg/FFprobe NAO ENCONTRADOS."
                read -r -p "Deseja instalar o FFmpeg agora? (S/N): " install_ff
                if [[ "$install_ff" =~ ^[SsYy]$ ]]; then
                    if install_ffmpeg_unix && command -v ffmpeg >/dev/null 2>&1; then
                        HAS_FFMPEG="S"
                        FFMPEG_BIN="$(command -v ffmpeg)"
                        echo "[OK] FFmpeg instalado."
                    fi
                fi
            fi

            echo ""
            if [ -z "$SAVED_OUTDIR" ]; then
                read -r -p "Onde deseja salvar os arquivos? (Ex: $HOME/Downloads): " outdir
                if [ -z "$outdir" ]; then
                    echo "[!] Caminho invalido."
                    read -r -p "Pressione ENTER para voltar..." _
                    continue
                fi
                SAVED_OUTDIR="$outdir"
            else
                outdir="$SAVED_OUTDIR"
                echo "[SISTEMA] Pasta de destino: $outdir"
            fi

            mkdir -p -- "$outdir" || {
                echo "[!] Nao foi possivel criar a pasta: $outdir"
                read -r -p "Pressione ENTER para voltar..." _
                continue
            }

            echo ""
            read -r -p "Cole o link do video ou playlist: " url
            if [ -z "$url" ]; then
                echo "[!] Link invalido."
                read -r -p "Pressione ENTER para voltar..." _
                continue
            fi

            EXTRA_ARGS=()
            if [[ "$url" == *"list="* || "$url" == *"/playlist?"* ]]; then
                pl_choice="$SAVED_PLAYLIST"
                if [ -z "$pl_choice" ]; then
                    echo ""
                    echo "[?] O link parece ser uma playlist."
                    echo "[1] Baixar tudo (Playlist completa)"
                    echo "[2] Apenas o video do link"
                    read -r -p "Escolha (1/2): " pl_choice
                fi
                if [ "$pl_choice" == "1" ]; then
                    EXTRA_ARGS+=(--yes-playlist)
                else
                    EXTRA_ARGS+=(--no-playlist)
                fi
            else
                EXTRA_ARGS+=(--no-playlist)
            fi

            echo ""
            echo "[1] MP4 Compativel (H.264/AAC - recomendado)"
            echo "[2] Qualidade Maxima Original (4K / MKV)"
            echo "[3] Qualidade Media / Leve (Ate 720p - MP4)"
            echo "[4] Apenas Audio (MP3)"
            echo "[5] Somente Video"
            read -r -p "Sua escolha (1-5): " qual

            FORMAT=""
            case "$qual" in
                1)
                    if [ "$HAS_FFMPEG" == "S" ]; then
                        FORMAT="bv*[vcodec^=avc1]+ba[acodec^=mp4a]/b[ext=mp4]/bv*+ba/b"
                        EXTRA_ARGS+=(-S "ext:mp4:m4a,vcodec:h264,acodec:m4a" --merge-output-format mp4)
                    else
                        FORMAT="b[ext=mp4]/best"
                    fi
                    ;;
                2)
                    if [ "$HAS_FFMPEG" == "S" ]; then
                        FORMAT="bestvideo+bestaudio/best"
                        EXTRA_ARGS+=(--merge-output-format mkv)
                    else
                        FORMAT="best"
                    fi
                    ;;
                3)
                    if [ "$HAS_FFMPEG" == "S" ]; then
                        FORMAT="bv*[height<=720][vcodec^=avc1]+ba[acodec^=mp4a]/b[height<=720][ext=mp4]/bv*[height<=720]+ba/b[height<=720]/b"
                        EXTRA_ARGS+=(--merge-output-format mp4)
                    else
                        FORMAT="b[height<=720]/best"
                    fi
                    ;;
                4)
                    if [ "$HAS_FFMPEG" != "S" ]; then
                        echo "[!] FFmpeg e necessario para converter para MP3. Baixando melhor audio original."
                        FORMAT="bestaudio/best"
                    else
                        FORMAT="bestaudio/best"
                        EXTRA_ARGS+=(--extract-audio --audio-format mp3 --audio-quality 0)
                    fi
                    ;;
                5)
                    FORMAT="bestvideo"
                    ;;
                *)
                    echo "[!] Opcao invalida."
                    read -r -p "Pressione ENTER para voltar..." _
                    continue
                    ;;
            esac

            [ "$OPT_SPONSOR" == "S" ] && EXTRA_ARGS+=(--sponsorblock-remove all)
            if [ "$OPT_SUBS" == "S" ]; then
                EXTRA_ARGS+=(--write-subs --embed-subs --sub-langs "pt,en.*")
                [ "$OPT_AUTO_SUBS" == "S" ] && EXTRA_ARGS+=(--write-auto-subs)
            fi
            [ "$OPT_METADATA" == "S" ] && EXTRA_ARGS+=(--add-metadata --embed-thumbnail)
            [ "$HAS_FFMPEG" == "S" ] && EXTRA_ARGS+=(--ffmpeg-location "$FFMPEG_BIN")

            EXTRA_ARGS+=(--remote-components ejs:github)
            if command -v deno >/dev/null 2>&1; then
                EXTRA_ARGS+=(--js-runtimes "deno:$(command -v deno)")
            elif command -v node >/dev/null 2>&1; then
                EXTRA_ARGS+=(--js-runtimes "node:$(command -v node)")
            fi

            echo ""
            echo "[SISTEMA] Iniciando download em: $outdir"
            "$YTDLP_EXEC" -f "$FORMAT" "${EXTRA_ARGS[@]}" -o "$outdir/%(uploader,channel,extractor)s - %(title).150B.%(ext)s" --restrict-filenames -- "$url"
            DL_CODE=$?
            echo ""
            if [ "$DL_CODE" -eq 0 ]; then
                echo "[OK] Download concluido com sucesso!"
            else
                echo "[!] Erro durante o download (codigo de saida: $DL_CODE)."
            fi
            read -r -p "Pressione ENTER para voltar ao menu..." _
            ;;
        2)
            while true; do
                clear
                echo "=================================================="
                echo "        AREA DE LIMPEZA SEGURA"
                echo "=================================================="
                echo "[1] Limpar APENAS Videos (.mp4, .webm, .mkv)"
                echo "[2] Limpar APENAS Audios (.mp3, .m4a, .opus, .flac)"
                echo "[3] Limpar Temporarios Quebrados (.part, .ytdl)"
                echo "[4] Limpar TODAS as Midias + Temporarios"
                echo "[5] Voltar ao Menu Principal"
                echo ""
                read -r -p "Escolha uma opcao (1-5): " op_limpa
                [ "$op_limpa" == "5" ] && break

                default_dir="${SAVED_OUTDIR:-$PWD}"
                read -r -p "Pasta para limpar [ENTER = $default_dir]: " limpadir
                limpadir="${limpadir:-$default_dir}"
                if [ ! -d "$limpadir" ]; then
                    echo "[!] A pasta nao existe: $limpadir"
                    read -r -p "Pressione ENTER para continuar..." _
                    continue
                fi

                case "$op_limpa" in
                    1) cleanup_files_bash "$limpadir" "*.mp4" "*.webm" "*.mkv" ;;
                    2) cleanup_files_bash "$limpadir" "*.mp3" "*.m4a" "*.opus" "*.flac" "*.wav" ;;
                    3) cleanup_files_bash "$limpadir" "*.part" "*.ytdl" "*.f[0-9]*.mp4" "*.f[0-9]*.webm" ;;
                    4) cleanup_files_bash "$limpadir" "*.mp4" "*.webm" "*.mkv" "*.mp3" "*.m4a" "*.opus" "*.flac" "*.wav" "*.part" "*.ytdl" ;;
                    *) echo "[!] Opcao invalida." ;;
                esac
                read -r -p "Pressione ENTER para continuar..." _
            done
            ;;
        3)
            while true; do
                clear
                echo "=================================================="
                echo "             CONFIGURACOES DE DOWNLOAD"
                echo "=================================================="
                echo "[1] SponsorBlock (Pular Intros): [$OPT_SPONSOR]"
                echo "[2] Legendas (Baixar e Embutir): [$OPT_SUBS]"
                echo "[3] Legendas Automaticas (YT):   [$OPT_AUTO_SUBS]"
                echo "[4] Metadados e Capa:            [$OPT_METADATA]"
                echo "[5] Resetar Pasta e Preferencias"
                echo "[6] Voltar ao Menu Principal"
                echo ""
                read -r -p "Escolha uma opcao (1-6): " op_conf
                case "$op_conf" in
                    1) [ "$OPT_SPONSOR" == "S" ] && OPT_SPONSOR="N" || OPT_SPONSOR="S" ;;
                    2) [ "$OPT_SUBS" == "S" ] && OPT_SUBS="N" || OPT_SUBS="S" ;;
                    3) [ "$OPT_AUTO_SUBS" == "S" ] && OPT_AUTO_SUBS="N" || OPT_AUTO_SUBS="S" ;;
                    4) [ "$OPT_METADATA" == "S" ] && OPT_METADATA="N" || OPT_METADATA="S" ;;
                    5) SAVED_OUTDIR=""; SAVED_PLAYLIST=""; echo "[OK] Resetado."; sleep 1 ;;
                    6) break ;;
                esac
            done
            ;;
        4)
            clear
            echo "--- GERENCIAR DEPENDENCIAS ---"
            resolve_ytdlp_bash
            if [ -n "$YTDLP_EXEC" ]; then
                echo "[OK] yt-dlp: $("$YTDLP_EXEC" --version 2>/dev/null) ($YTDLP_EXEC)"
            else
                echo "[!] yt-dlp: NAO ENCONTRADO"
            fi
            if command -v ffmpeg >/dev/null 2>&1; then
                echo "[OK] FFmpeg: $(command -v ffmpeg)"
            else
                echo "[!] FFmpeg: NAO ENCONTRADO"
            fi
            echo ""
            echo "[1] Instalar/Atualizar yt-dlp (/usr/local/bin)"
            echo "[2] Instalar FFmpeg"
            echo "[3] Voltar"
            read -r -p "Escolha: " dep_op
            if [ "$dep_op" == "1" ]; then
                sudo curl -fL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp" -o /usr/local/bin/yt-dlp && sudo chmod a+rx /usr/local/bin/yt-dlp
            elif [ "$dep_op" == "2" ]; then
                install_ffmpeg_unix
            fi
            read -r -p "Pressione ENTER para continuar..." _
            ;;
        5)
            clear
            resolve_ytdlp_bash
            if [ -z "$YTDLP_EXEC" ]; then
                echo "[!] yt-dlp nao encontrado."
            else
                echo "[SISTEMA] Atualizando $YTDLP_EXEC..."
                "$YTDLP_EXEC" -U || sudo "$YTDLP_EXEC" -U
            fi
            read -r -p "Pressione ENTER para continuar..." _
            ;;
        6)
            echo "Encerrando..."
            exit 0
            ;;
        *)
            echo "Opcao invalida."
            sleep 1
            ;;
    esac
done
exit 0

:BATCH
setlocal DisableDelayedExpansion
chcp 65001 >nul 2>&1
set "SCRIPT_DIR=%~dp0"
set "OPT_SPONSOR=N"
set "OPT_SUBS=N"
set "OPT_AUTO_SUBS=N"
set "OPT_METADATA=S"
set "SAVED_OUTDIR="

:menu_principal
cls
echo ==================================================
echo        DOWNLOADER DE VIDEOS (YT-DLP CLI)          
echo ==================================================
echo  (Dica: para a versao Desktop completa, use o app Tauri)
echo.
echo [1] Baixar Videos / Musicas
echo [2] Limpeza Segura (Previa + Confirmacao)
echo [3] Configuracoes (SponsorBlock, Legendas, etc.)
echo [4] Gerenciar Dependencias (yt-dlp, FFmpeg)
echo [5] Atualizar yt-dlp
echo [6] Sair
echo.
set "opcao="
set /p "opcao=Escolha uma opcao (1-6): "
if not defined opcao goto menu_principal
if "%opcao%"=="1" goto baixar_midia
if "%opcao%"=="2" goto menu_limpeza
if "%opcao%"=="3" goto menu_config
if "%opcao%"=="4" goto menu_deps
if "%opcao%"=="5" goto atualizar_ytdlp
if "%opcao%"=="6" exit /b 0
goto menu_principal

:baixar_midia
cls
echo --- AREA DE DOWNLOAD ---
call :resolve_tools
if not defined YTDLP_BIN (
    echo [!] yt-dlp nao encontrado.
    set "inst="
    set /p "inst=Baixar yt-dlp.exe para a pasta do script agora? (S/N): "
    if /i "%inst%"=="S" (
        curl -fL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -o "%SCRIPT_DIR%yt-dlp.exe"
        call :resolve_tools
    )
)
if not defined YTDLP_BIN (
    echo [!] yt-dlp indisponivel.
    pause
    goto menu_principal
)
echo [OK] yt-dlp: %YTDLP_BIN%

if defined FFMPEG_PATH (
    echo [OK] FFmpeg: %FFMPEG_PATH%
) else (
    echo [!] FFmpeg nao encontrado. Videos MP4/MP3 podem precisar do FFmpeg.
    set "instf="
    set /p "instf=Instalar FFmpeg via WinGet? (S/N): "
    if /i "%instf%"=="S" (
        winget install --id=Gyan.FFmpeg -e --accept-package-agreements --accept-source-agreements
        call :resolve_tools
    )
)

echo.
if not defined SAVED_OUTDIR (
    echo [DICA] Deixe em branco para abrir o seletor de pastas.
    set "outdir="
    set /p "outdir=Onde deseja salvar os arquivos? (ou ENTER para seletor): "
    if not defined outdir (
        for /f "usebackq delims=" %%I in (`powershell -NoProfile -STA -Command "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description = 'Selecione a pasta para salvar os downloads'; $f.ShowNewFolderButton = $true; $top = New-Object System.Windows.Forms.Form; $top.TopMost = $true; if($f.ShowDialog($top) -eq 'OK'){ $f.SelectedPath }"`) do set "outdir=%%I"
    )
    if not defined outdir (
        echo [!] Nenhuma pasta selecionada.
        pause
        goto menu_principal
    )
    set "SAVED_OUTDIR=%outdir%"
) else (
    set "outdir=%SAVED_OUTDIR%"
    echo [SISTEMA] Pasta de destino: %outdir%
)

if not exist "%outdir%" (
    mkdir "%outdir%" 2>nul
    if not exist "%outdir%" (
        echo [!] Nao foi possivel criar a pasta: %outdir%
        pause
        goto menu_principal
    )
)

echo.
set "url="
set /p "url=Cole o link do video ou playlist: "
if not defined url (
    echo [!] Link invalido.
    pause
    goto menu_principal
)

rem Detecta playlist com PowerShell sem usar pipe cmd (evita quebra com '&' na URL)
set "IS_PL_LINK=N"
set "CHECK_URL=%url%"
powershell -NoProfile -Command "$u=$env:CHECK_URL; if($u -match 'list=|/playlist\?'){ exit 0 } else { exit 1 }"
if not errorlevel 1 set "IS_PL_LINK=S"

set "PL_ARG=--no-playlist"
if "%IS_PL_LINK%"=="S" (
    echo.
    echo [?] O link parece ser uma playlist.
    echo [1] Baixar tudo (Playlist completa)
    echo [2] Apenas o video do link
    set "pl_choice="
    set /p "pl_choice=Escolha (1/2): "
    if "%pl_choice%"=="1" set "PL_ARG=--yes-playlist"
)

echo.
echo [1] MP4 Compativel (H.264/AAC - recomendado)
echo [2] Qualidade Maxima Original (4K / MKV)
echo [3] Qualidade Media / Leve (Ate 720p - MP4)
echo [4] Apenas Audio (MP3)
echo [5] Somente Video
set "qual="
set /p "qual=Sua escolha (1-5): "

set "FORMAT="
set "EXTRA_ARGS=%PL_ARG% --restrict-filenames --remote-components ejs:github"
if defined JS_RUNTIME_ARG set "EXTRA_ARGS=%EXTRA_ARGS% --js-runtimes %JS_RUNTIME_ARG%"
if "%qual%"=="1" (
    if defined FFMPEG_PATH (
        set "FORMAT=bv*[vcodec^=avc1]+ba[acodec^=mp4a]/b[ext=mp4]/bv*+ba/b"
        set "EXTRA_ARGS=%EXTRA_ARGS% -S ext:mp4:m4a,vcodec:h264,acodec:m4a --merge-output-format mp4"
    ) else (
        set "FORMAT=b[ext=mp4]/best"
    )
) else if "%qual%"=="2" (
    if defined FFMPEG_PATH (
        set "FORMAT=bestvideo+bestaudio/best"
        set "EXTRA_ARGS=%EXTRA_ARGS% --merge-output-format mkv"
    ) else (
        set "FORMAT=best"
    )
) else if "%qual%"=="3" (
    if defined FFMPEG_PATH (
        set "FORMAT=bv*[height<=720][vcodec^=avc1]+ba[acodec^=mp4a]/b[height<=720][ext=mp4]/bv*[height<=720]+ba/b[height<=720]/b"
        set "EXTRA_ARGS=%EXTRA_ARGS% --merge-output-format mp4"
    ) else (
        set "FORMAT=b[height<=720]/best"
    )
) else if "%qual%"=="4" (
    set "FORMAT=bestaudio/best"
    if defined FFMPEG_PATH (
        set "EXTRA_ARGS=%EXTRA_ARGS% --extract-audio --audio-format mp3 --audio-quality 0"
    ) else (
        echo [!] FFmpeg ausente: baixando audio original sem conversao MP3.
    )
) else if "%qual%"=="5" (
    set "FORMAT=bestvideo"
) else (
    echo [!] Opcao invalida.
    pause
    goto menu_principal
)

if "%OPT_SPONSOR%"=="S" set "EXTRA_ARGS=%EXTRA_ARGS% --sponsorblock-remove all"
if "%OPT_SUBS%"=="S" set "EXTRA_ARGS=%EXTRA_ARGS% --write-subs --embed-subs --sub-langs pt,en.*"
if "%OPT_SUBS%"=="S" if "%OPT_AUTO_SUBS%"=="S" set "EXTRA_ARGS=%EXTRA_ARGS% --write-auto-subs"
if "%OPT_METADATA%"=="S" set "EXTRA_ARGS=%EXTRA_ARGS% --add-metadata --embed-thumbnail"

echo.
echo =================================
echo Iniciando download...
echo =================================
echo.

if defined FFMPEG_PATH (
    "%YTDLP_BIN%" -f "%FORMAT%" %EXTRA_ARGS% --ffmpeg-location "%FFMPEG_PATH%" -o "%outdir%\%%(uploader,channel,extractor)s - %%(title).150B.%%(ext)s" -- "%url%"
) else (
    "%YTDLP_BIN%" -f "%FORMAT%" %EXTRA_ARGS% -o "%outdir%\%%(uploader,channel,extractor)s - %%(title).150B.%%(ext)s" -- "%url%"
)

if errorlevel 1 (
    echo.
    echo [!] ERRO AO BAIXAR O VIDEO (exit code: %errorlevel%)
) else (
    echo.
    echo [OK] Download concluido!
)
pause
goto menu_principal

:menu_limpeza
cls
echo ==================================================
echo        AREA DE LIMPEZA SEGURA
echo ==================================================
echo [1] Limpar APENAS Videos (.mp4, .webm, .mkv)
echo [2] Limpar APENAS Audios (.mp3, .m4a, .opus, .flac)
echo [3] Limpar Temporarios Quebrados (.part, .ytdl)
echo [4] Limpar TODAS as Midias + Temporarios
echo [5] Voltar ao Menu Principal
echo.
set "op_limpa="
set /p "op_limpa=Escolha uma opcao (1-5): "
if "%op_limpa%"=="5" goto menu_principal

set "CLEAN_PATTERNS="
if "%op_limpa%"=="1" set "CLEAN_PATTERNS=*.mp4,*.webm,*.mkv"
if "%op_limpa%"=="2" set "CLEAN_PATTERNS=*.mp3,*.m4a,*.opus,*.flac,*.wav"
if "%op_limpa%"=="3" set "CLEAN_PATTERNS=*.part,*.ytdl"
if "%op_limpa%"=="4" set "CLEAN_PATTERNS=*.mp4,*.webm,*.mkv,*.mp3,*.m4a,*.opus,*.flac,*.wav,*.part,*.ytdl"
if not defined CLEAN_PATTERNS goto menu_limpeza

set "default_dir=%SAVED_OUTDIR%"
if not defined default_dir set "default_dir=%CD%"
set "limpadir="
set /p "limpadir=Pasta para limpar [ENTER = %default_dir%]: "
if not defined limpadir set "limpadir=%default_dir%"
if not exist "%limpadir%" (
    echo [!] A pasta nao existe: %limpadir%
    pause
    goto menu_limpeza
)

set "CLEAN_DIR=%limpadir%"
powershell -NoProfile -Command "$d=$env:CLEAN_DIR; $pats=$env:CLEAN_PATTERNS -split ','; $files=Get-ChildItem -LiteralPath $d -File -ErrorAction SilentlyContinue | Where-Object { $n=$_.Name; ($pats | Where-Object { $n -like $_ }).Count -gt 0 }; if(!$files){ Write-Host '[INFO] Nenhum arquivo correspondente encontrado.'; exit 0 }; $mb=[math]::Round((($files | Measure-Object Length -Sum).Sum / 1MB), 2); Write-Host ('[PREVIA] ' + $files.Count + ' arquivo(s) (' + $mb + ' MB):'); $files | Select-Object -First 15 | ForEach-Object { Write-Host ('  - ' + $_.Name) }; $ans = Read-Host 'Enviar para a Lixeira do Windows? (S/N)'; if($ans -match '^[SsYy]$'){ Add-Type -AssemblyName Microsoft.VisualBasic; foreach($f in $files){ [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($f.FullName,'OnlyErrorDialogs','SendToRecycleBin') }; Write-Host '[OK] Arquivos enviados para a Lixeira.' } else { Write-Host '[INFO] Limpeza cancelada.' }"
pause
goto menu_limpeza

:menu_config
cls
echo ==================================================
echo             CONFIGURACOES DE DOWNLOAD
echo ==================================================
echo [1] SponsorBlock (Pular Intros/Sponsors): [%OPT_SPONSOR%]
echo [2] Legendas (Baixar e Embutir pt/en):    [%OPT_SUBS%]
echo [3] Legendas Automaticas (YouTube):       [%OPT_AUTO_SUBS%]
echo [4] Metadados e Capa (Thumbnails):        [%OPT_METADATA%]
echo [5] Resetar Pasta Salva
echo [6] Voltar
echo.
set "opc="
set /p "opc=Escolha uma opcao (1-6): "
if "%opc%"=="1" (
    if "%OPT_SPONSOR%"=="S" (set "OPT_SPONSOR=N") else (set "OPT_SPONSOR=S")
    goto menu_config
)
if "%opc%"=="2" (
    if "%OPT_SUBS%"=="S" (set "OPT_SUBS=N") else (set "OPT_SUBS=S")
    goto menu_config
)
if "%opc%"=="3" (
    if "%OPT_AUTO_SUBS%"=="S" (set "OPT_AUTO_SUBS=N") else (set "OPT_AUTO_SUBS=S")
    goto menu_config
)
if "%opc%"=="4" (
    if "%OPT_METADATA%"=="S" (set "OPT_METADATA=N") else (set "OPT_METADATA=S")
    goto menu_config
)
if "%opc%"=="5" (
    set "SAVED_OUTDIR="
    echo [OK] Pasta resetada.
    timeout /t 1 >nul
    goto menu_config
)
goto menu_principal

:menu_deps
cls
call :resolve_tools
echo ==================================================
echo             GERENCIAR DEPENDENCIAS
echo ==================================================
echo.
if defined YTDLP_BIN (
    for /f "tokens=*" %%v in ('"%YTDLP_BIN%" --version 2^>nul') do echo yt-dlp: [OK] %%v ^(%YTDLP_BIN%^)
) else (
    echo yt-dlp: [!] NAO ENCONTRADO
)
if defined FFMPEG_PATH (
    echo FFmpeg: [OK] %FFMPEG_PATH%
) else (
    echo FFmpeg: [!] NAO ENCONTRADO
)
echo.
echo [1] Instalar/Atualizar yt-dlp.exe local (%SCRIPT_DIR%yt-dlp.exe)
echo [2] Instalar FFmpeg (via WinGet)
echo [3] Voltar
echo.
set "dep_op="
set /p "dep_op=Escolha: "
if "%dep_op%"=="1" (
    curl -fL "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -o "%SCRIPT_DIR%yt-dlp.exe"
    pause
    goto menu_deps
)
if "%dep_op%"=="2" (
    winget install --id=Gyan.FFmpeg -e --accept-package-agreements --accept-source-agreements
    pause
    goto menu_deps
)
goto menu_principal

:atualizar_ytdlp
cls
call :resolve_tools
if not defined YTDLP_BIN (
    echo [!] yt-dlp nao encontrado. Use a opcao [4] para baixar.
) else (
    echo [SISTEMA] Atualizando %YTDLP_BIN%...
    "%YTDLP_BIN%" -U
)
echo.
pause
goto menu_principal

:resolve_tools
set "YTDLP_BIN="
if exist "%SCRIPT_DIR%yt-dlp.exe" (
    set "YTDLP_BIN=%SCRIPT_DIR%yt-dlp.exe"
) else (
    for /f "delims=" %%i in ('where yt-dlp 2^>nul') do if not defined YTDLP_BIN set "YTDLP_BIN=%%i"
)
set "FFMPEG_PATH="
for /f "delims=" %%i in ('where ffmpeg 2^>nul') do if not defined FFMPEG_PATH set "FFMPEG_PATH=%%i"
if not defined FFMPEG_PATH if exist "%LOCALAPPDATA%\Microsoft\WinGet\Links\ffmpeg.exe" set "FFMPEG_PATH=%LOCALAPPDATA%\Microsoft\WinGet\Links\ffmpeg.exe"
set "JS_RUNTIME_ARG="
where deno >nul 2>nul && set "JS_RUNTIME_ARG=deno"
if not defined JS_RUNTIME_ARG where node >nul 2>nul && set "JS_RUNTIME_ARG=node"
exit /b 0
