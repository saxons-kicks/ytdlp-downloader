use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FriendlyError {
    pub title: String,
    pub message: String,
    pub suggestion: String,
}

pub fn diagnose_ytdlp_error(stderr: &str) -> FriendlyError {
    let lower = stderr.to_ascii_lowercase();

    if lower.contains("sign in to confirm") || lower.contains("not a bot") || lower.contains("confirm your age") {
        return FriendlyError {
            title: "Autenticacao ou verificacao do site exigida".into(),
            message: "O site pediu login, confirmacao de idade (+18) ou verificacao anti-bot.".into(),
            suggestion: "Ative 'Cookies do Navegador' nas Configuracoes (ex: Chrome, Edge ou Firefox) e tente novamente.".into(),
        };
    }

    if lower.contains("private video") || lower.contains("members-only") || lower.contains("join this channel") {
        return FriendlyError {
            title: "Video privado ou exclusivo para membros".into(),
            message: "Este conteudo exige uma conta com permissao para visualizar.".into(),
            suggestion: "Faca login no seu navegador e selecione esse navegador em Configuracoes > Cookies.".into(),
        };
    }

    if lower.contains("not available in your country") || lower.contains("geo-restricted") {
        return FriendlyError {
            title: "Bloqueio geografico".into(),
            message: "O video nao esta disponivel na sua regiao atual.".into(),
            suggestion: "Verifique a disponibilidade regional do conteudo.".into(),
        };
    }

    if lower.contains("challenge solving failed")
        || lower.contains("signature solving failed")
        || lower.contains("http error 403")
    {
        return FriendlyError {
            title: "Bloqueio HTTP 403 / desafio JS do YouTube".into(),
            message: "O YouTube bloqueou o stream (403 Forbidden) ou falhou ao resolver o desafio JavaScript (EJS).".into(),
            suggestion: "Atualize o yt-dlp em 'Doctor & Deps' (binario oficial ja inclui EJS), confira se Node/Deno esta detectado e tente ativar Cookies do Navegador se persistir.".into(),
        };
    }

    if lower.contains("ffmpeg is not installed") || lower.contains("ffprobe and ffmpeg not found") {
        return FriendlyError {
            title: "FFmpeg nao encontrado".into(),
            message: "O FFmpeg e necessario para unir video+audio em MP4, converter MP3 ou gerar GIFs.".into(),
            suggestion: "Abra a aba 'Doctor & Deps' e clique em 'Instalar FFmpeg'.".into(),
        };
    }

    if lower.contains("unable to download webpage")
        || lower.contains("getaddrinfo failed")
        || lower.contains("timed out")
        || lower.contains("connection reset")
    {
        return FriendlyError {
            title: "Falha de conexao com o servidor".into(),
            message: "Nao foi possivel conectar ao site do video.".into(),
            suggestion: "Verifique sua internet, VPN/proxy ou tente novamente em alguns segundos.".into(),
        };
    }

    if lower.contains("video unavailable") || lower.contains("has been removed") || lower.contains("http error 404") {
        return FriendlyError {
            title: "Conteudo indisponivel ou removido".into(),
            message: "O link nao existe mais ou o video foi retirado do ar.".into(),
            suggestion: "Confira se o link foi copiado por completo.".into(),
        };
    }

    if lower.contains("no space left on device") {
        return FriendlyError {
            title: "Espaco em disco insuficiente".into(),
            message: "A unidade de destino ficou sem espaco livre durante o download.".into(),
            suggestion: "Use a aba 'Limpeza Segura' ou escolha outra pasta de destino.".into(),
        };
    }

    if lower.contains("unsupported url") {
        return FriendlyError {
            title: "Link nao suportado".into(),
            message: "O yt-dlp nao reconheceu uma midia valida nesse endereco.".into(),
            suggestion: "Cole o link direto do video, reel, clipe ou playlist e tente atualizar o yt-dlp em 'Doctor & Deps'.".into(),
        };
    }

    FriendlyError {
        title: "Erro durante o download".into(),
        message: stderr
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Falha desconhecida ao executar yt-dlp.")
            .trim()
            .chars()
            .take(240)
            .collect(),
        suggestion: "Abra o painel 'Log ao Vivo' no rodape para ver a saida completa ou atualize o yt-dlp em 'Doctor & Deps'.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnoses_bot_and_ffmpeg_and_network_errors() {
        let bot = diagnose_ytdlp_error("ERROR: Sign in to confirm you're not a bot");
        assert!(bot.suggestion.contains("Cookies"));

        let ff = diagnose_ytdlp_error("ERROR: ffmpeg is not installed. Please install.");
        assert!(ff.title.contains("FFmpeg"));

        let net = diagnose_ytdlp_error("ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>");
        assert!(net.title.contains("conexao"));

        let ejs = diagnose_ytdlp_error("WARNING: n challenge solving failed\nERROR: unable to download video data: HTTP Error 403: Forbidden");
        assert!(ejs.title.contains("403"));
        assert!(ejs.suggestion.contains("Doctor"));
    }
}
