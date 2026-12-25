use super::*;
use crate::i18n::tr3;

pub const BACKUP_FILE: &str = "ultimate-mugen-settings.cfg";
const MAX_BACKUP_LEN: usize = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BackupError {
    Missing,
    TooLarge,
    Invalid,
    NewerVersion,
    Write,
}

impl BackupError {
    pub fn message(self) -> String {
        match self {
            BackupError::Missing => tr3(
                "Nenhum backup encontrado · exporte primeiro",
                "No backup found · export first",
                "No se encontró copia · exporta primero",
            ),
            BackupError::TooLarge => tr3(
                "Arquivo de configurações grande demais",
                "Settings file is too large",
                "El archivo de ajustes es demasiado grande",
            ),
            BackupError::Invalid => tr3(
                "Arquivo de configurações inválido",
                "Invalid settings file",
                "Archivo de ajustes inválido",
            ),
            BackupError::NewerVersion => tr3(
                "Backup de uma versão mais nova do jogo",
                "Backup from a newer game version",
                "Copia de una versión más nueva del juego",
            ),
            BackupError::Write => tr3(
                "Não foi possível gravar o arquivo de configurações",
                "Could not write the settings file",
                "No se pudo escribir el archivo de ajustes",
            ),
        }
        .to_string()
    }
}

impl Settings {
    pub fn export_backup(&self) -> Result<(), BackupError> {
        self.write_backup(BACKUP_FILE)
    }

    fn write_backup(&self, name: &str) -> Result<(), BackupError> {
        let text = self.to_text();
        crate::storage::write(name, &text);
        if crate::storage::read(name).as_deref() == Some(text.as_str()) {
            Ok(())
        } else {
            Err(BackupError::Write)
        }
    }

    pub fn import_backup() -> Result<Settings, BackupError> {
        Self::read_backup(BACKUP_FILE)
    }

    fn read_backup(name: &str) -> Result<Settings, BackupError> {
        let text = crate::storage::read(name).ok_or(BackupError::Missing)?;
        Self::parse_backup(&text)
    }

    pub fn parse_backup(text: &str) -> Result<Settings, BackupError> {
        if text.len() > MAX_BACKUP_LEN {
            return Err(BackupError::TooLarge);
        }
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.contains('\0') {
            return Err(BackupError::Invalid);
        }
        let defaults = Settings::default().to_text();
        let known: Vec<&str> = defaults
            .lines()
            .filter_map(|line| line.split_once('=').map(|(key, _)| key))
            .filter(|key| *key != "version")
            .collect();
        let mut version = None;
        let mut data_keys = 0usize;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if key == "version" {
                let parsed = value
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| BackupError::Invalid)?;
                if parsed == 0 {
                    return Err(BackupError::Invalid);
                }
                version = Some(parsed);
            } else if known.contains(&key) {
                data_keys += 1;
            }
        }
        match version {
            None => return Err(BackupError::Invalid),
            Some(version) if version > FORMAT_VERSION => return Err(BackupError::NewerVersion),
            Some(_) => {}
        }
        if data_keys == 0 {
            return Err(BackupError::Invalid);
        }
        Ok(Settings::from_text(text))
    }
}

#[cfg(test)]
#[path = "transfer_tests.rs"]
mod tests;
