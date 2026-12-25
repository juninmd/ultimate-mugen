use crate::i18n::tr3;
use ume_market::MarketError;

pub fn describe(e: &MarketError, has_token: bool) -> String {
    match e {
        MarketError::Network(m) => format!("{}: {m}", tr3("Falha de rede", "Network error", "Error de red")),
        MarketError::NotFound if has_token => tr3("O token salvo não alcança este repositório. No GitHub, inclua ele no token.", "The saved token does not reach this repository. Add it to the token on GitHub.", "El token guardado no alcanza este repositorio. Inclúyelo en el token en GitHub.").into(),
        MarketError::NotFound => tr3("Não encontrado. Se o repositório for privado, aperte T e salve um token para ele.", "Not found. If the repository is private, press T and save a token for it.", "No encontrado. Si el repositorio es privado, pulsa T y guarda un token para él.").into(),
        MarketError::BadToken => tr3("O GitHub recusou o token: expirou, foi revogado ou colado errado. Troque com T (repositório) ou H (geral).", "GitHub refused the token: expired, revoked or pasted wrong. Change it with T (repository) or H (general).", "GitHub rechazó el token: caducó, fue revocado o se pegó mal. Cámbialo con T (repositorio) o H (general).").into(),
        MarketError::Forbidden if has_token => tr3("O token não pode ler este repositório: dê a ele Contents com Read-only no GitHub.", "The token cannot read this repository: give it Contents with Read-only on GitHub.", "El token no puede leer este repositorio: dale Contents con Read-only en GitHub.").into(),
        MarketError::RateLimited {
            reset_epoch: Some(t),
        } => {
            let wait = t.saturating_sub(ume_market::now_secs()).div_ceil(60);
            crate::i18n::fill(tr3("Limite de requisições do GitHub atingido; tente em ~{wait} min ou informe um token.", "GitHub rate limit reached; try again in ~{wait} min or provide a token.", "Límite de peticiones de GitHub alcanzado; prueba en ~{wait} min o indica un token."), &[("wait", &wait.to_string())])
        }
        MarketError::RateLimited { reset_epoch: None } => {
            tr3("Limite de requisições do GitHub atingido; tente mais tarde ou informe um token.", "GitHub rate limit reached; try again later or provide a token.", "Límite de peticiones de GitHub alcanzado; prueba más tarde o indica un token.").into()
        }
        MarketError::Forbidden => tr3("Acesso negado pelo GitHub.", "Access denied by GitHub.", "Acceso denegado por GitHub.").into(),
        MarketError::Http(c) => format!("{} (HTTP {c}).", tr3("Resposta inesperada do GitHub", "Unexpected GitHub response", "Respuesta inesperada de GitHub")),
        MarketError::TooLarge => tr3("Download maior que o limite permitido.", "Download exceeds the allowed limit.", "La descarga supera el límite permitido.").into(),
        MarketError::Invalid(m) => m.clone(),
        MarketError::HostNotAllowed => tr3("Bloqueado: só é permitido baixar de github.com.", "Blocked: downloads are only allowed from github.com.", "Bloqueado: solo se permite descargar de github.com.").into(),
        MarketError::Cancelled => tr3("Cancelado.", "Cancelled.", "Cancelado.").into(),
    }
}
