use super::*;

pub(super) fn backup_rows() -> Vec<Row> {
    vec![
        row(
            Act::ExportSettings,
            tr3(
                "Exportar configurações",
                "Export settings",
                "Exportar ajustes",
            ),
            tr3("Salvar", "Save", "Guardar"),
            tr3(
                "Grava um backup em ultimate-mugen-settings.cfg ao lado do jogo",
                "Writes a backup to ultimate-mugen-settings.cfg next to the game",
                "Guarda una copia en ultimate-mugen-settings.cfg junto al juego",
            ),
        ),
        row(
            Act::ImportSettings,
            tr3(
                "Importar configurações",
                "Import settings",
                "Importar ajustes",
            ),
            tr3("Carregar", "Load", "Cargar"),
            tr3(
                "Lê o backup e substitui as configurações atuais",
                "Reads the backup and replaces the current settings",
                "Lee la copia y reemplaza los ajustes actuales",
            ),
        ),
    ]
}

impl App {
    pub(crate) fn export_settings_action(&mut self) {
        self.msg = match self.settings.export_backup() {
            Ok(()) => format!(
                "{} {}",
                tr3(
                    "Configurações exportadas:",
                    "Settings exported:",
                    "Ajustes exportados:"
                ),
                crate::settings::BACKUP_FILE
            ),
            Err(e) => format!(
                "{}: {}",
                tr3("Falha ao exportar", "Export failed", "Error al exportar"),
                e.message()
            ),
        };
    }

    pub(crate) fn import_settings_action(&mut self) -> bool {
        match Settings::import_backup() {
            Ok(imported) => {
                self.settings = imported;
                self.ai_level = self.settings.difficulty;
                self.msg = tr3(
                    "Configurações importadas",
                    "Settings imported",
                    "Ajustes importados",
                )
                .into();
                true
            }
            Err(e) => {
                self.msg = format!(
                    "{}: {}",
                    tr3("Falha ao importar", "Import failed", "Error al importar"),
                    e.message()
                );
                false
            }
        }
    }
}
