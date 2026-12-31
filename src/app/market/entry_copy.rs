use crate::i18n::tr3;
use crate::market::ask::{new_token_url, Ask};

pub(super) struct AskCopy {
    pub title: String,
    pub lines: Vec<&'static str>,
    pub link: Option<(&'static str, String)>,
}

pub(super) fn copy_for(ask: &Ask, repo: Option<&ume_market::RepoRef>) -> AskCopy {
    let new_token = tr3(
        "Criar token no GitHub",
        "Create a token on GitHub",
        "Crear token en GitHub",
    );
    match ask {
        Ask::Repo => AskCopy {
            title: tr3("ADICIONAR REPOSITÓRIO DO GITHUB", "ADD GITHUB REPOSITORY", "AÑADIR REPOSITORIO DE GITHUB").into(),
            lines: vec![
                tr3("Cole ou digite o link (ex.: https://github.com/dono/repositorio) ou apenas dono/repositorio.", "Paste or type the link (e.g. https://github.com/owner/repository) or just owner/repository.", "Pega o escribe el enlace (p. ej. https://github.com/dueño/repositorio) o solo dueño/repositorio."),
                tr3("Repositório privado também serve: o jogo pede o token em seguida.", "A private repository works too: the game asks for its token next.", "Un repositorio privado también sirve: el juego pide el token después."),
            ],
            link: None,
        },
        Ask::RepoToken(_) => AskCopy {
            title: format!("{} {}", tr3("TOKEN DE", "TOKEN FOR", "TOKEN DE"), repo.map(|r| format!("{}/{}", r.owner, r.name)).unwrap_or_default()),
            lines: vec![
                tr3("Crie um token (fine-grained) só para este repositório, com a permissão Contents: Read-only.", "Create a fine-grained token for this repository only, with the permission Contents: Read-only.", "Crea un token (fine-grained) solo para este repositorio, con el permiso Contents: Read-only."),
                tr3("Ele fica salvo só neste aparelho, sem criptografia, e só é enviado para api.github.com.", "It is saved on this device only, unencrypted, and only ever sent to api.github.com.", "Se guarda solo en este dispositivo, sin cifrar, y solo se envía a api.github.com."),
                tr3("Não salve em aparelho de outra pessoa. Para cancelar o token, apague ele no GitHub.", "Do not save it on someone else's device. To cancel the token, delete it on GitHub.", "No lo guardes en el dispositivo de otra persona. Para anularlo, bórralo en GitHub."),
            ],
            link: Some((new_token, new_token_url(repo.map(|r| r.owner.as_str())))),
        },
        Ask::GeneralToken => AskCopy {
            title: tr3("TOKEN GERAL (opcional)", "GENERAL TOKEN (optional)", "TOKEN GENERAL (opcional)").into(),
            lines: vec![
                tr3("Aumenta de 60 para 5000 as consultas por hora ao GitHub. Não precisa de nenhuma permissão.", "Raises GitHub requests from 60 to 5000 per hour. It needs no permission at all.", "Aumenta de 60 a 5000 las consultas por hora a GitHub. No necesita ningún permiso."),
                tr3("Ele fica salvo só neste aparelho, sem criptografia, e só é enviado para api.github.com.", "It is saved on this device only, unencrypted, and only ever sent to api.github.com.", "Se guarda solo en este dispositivo, sin cifrar, y solo se envía a api.github.com."),
            ],
            link: Some((new_token, new_token_url(None))),
        },
    }
}
